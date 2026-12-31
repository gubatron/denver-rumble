use rumble_sim::*;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use wasm_bindgen::JsCast;
use web_sys::{
    HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlBuffer, WebGlUniformLocation,
    WebGlVertexArrayObject,
};
type Pt = [f32; 3];
const DARK: u32 = 0x202d38;
const GOLD: u32 = 0xffbc27;
const PAINT: u32 = 0xe1e2cf;
/// Friends, then enemies.
pub const TEAM: [u32; 2] = [0x35caff, 0xff9d1c];
/// The color around your own fighter.
pub const SELF: u32 = 0x9dff3c;
static MINE: AtomicUsize = AtomicUsize::new(0);
/// Paint `team` as friends from now on, whichever team the server put you in.
pub fn play_for(team: usize) {
    MINE.store(team & 1, Relaxed);
}
/// The color of a team as you see it.
pub fn tone(team: usize) -> u32 {
    TEAM[(team ^ MINE.load(Relaxed)) & 1]
}
pub const PICK: [u32; 12] = [
    0x4ebaff, 0x7cff96, 0xffdc35, 0xeb83ff, 0xff8640, 0xffec9d, 0xffd468, 0xff6154, 0xa8edff,
    0xbffa64, 0xffffff, 0xff7a2a,
];
pub const S: f32 = 0.755;
pub const C: f32 = 0.656;
pub fn screen(d: V, h: f32) -> V {
    V(d.0 * 0.8 + d.1 * 0.6, (-d.0 * 0.6 + d.1 * 0.8) * S - h * C)
}
/// How far the nearest or farthest bit of this fighter is from the plane in focus,
/// `focus` above the middle of the picture.
fn reach(p: &Player, cam: V, focus: f32) -> f32 {
    let f = p.role.figure();
    let away = (p.p - cam).dot(V(-0.6, 0.8)) * C + (p.height - focus) * S;
    let wide = f.bulk * 0.9 * C;
    // Some swing things well above their heads.
    (away - wide)
        .abs()
        .max((away + wide + f.tall * 1.6 * S).abs())
}
#[test]
fn motion_blur_follows_steps_but_not_jumps() {
    let way = travel(V(0.2, 0.), 1. / 60.);
    assert!((way.0 - 0.2).abs() < 1e-5);
    // Half the frames, twice the step, the same blur.
    assert!((travel(V(0.4, 0.), 1. / 30.).0 - way.0).abs() < 1e-5);
    assert_eq!(travel(V(30., 0.), 1. / 60.).len(), 0.);
}
#[test]
fn the_lens_reaches_all_of_a_boss() {
    let boss = Player {
        role: Role::Boss(Level::Underground),
        ..Default::default()
    };
    let tall = boss.role.figure().tall;
    assert!(reach(&boss, V(0., 0.), 1.) >= (tall - 1.) * S);
    // Up the screen is farther away, wherever the camera is.
    assert!(reach(&boss, V(3., -4.), 1.) != reach(&boss, V(-3., 4.), 1.));
    let small = Player::default();
    assert!(reach(&small, V(0., 0.), 1.) < reach(&boss, V(0., 0.), 1.) * 0.6);
}
pub fn unproject(d: V) -> V {
    V(d.0 * 0.8 - d.1 * 0.6 / S, d.0 * 0.6 + d.1 * 0.8 / S)
}
/// Triangles as position and color, then instances of baked models, and the
/// vertex ranges of props that keep their proportions around an anchor.
#[derive(Default)]
struct Mesh(
    Vec<f32>,
    Vec<models::Instance>,
    Finish,
    Vec<(std::ops::Range<usize>, Pt)>,
);
/// How `Mesh` turns a palette color into a surface.
#[derive(Clone, Copy, Default, PartialEq)]
enum Finish {
    /// Moving props: painted unless the palette says otherwise.
    #[default]
    Prop,
    /// Arena scenery: stone by default, with chamfered boxes.
    Scenery,
    /// Scenery under car paint wherever it would be stone.
    Lacquer,
    /// Everything shines.
    Glow,
}
// Surface numbers shared with scene.frag.
const PAINTED: u8 = 1;
const GLOWING: u8 = 2;
const METAL: u8 = 5;
const TINTED: u8 = 6;
const WOOD: u8 = 7;
const STONE: u8 = 9;
const BRICK: u8 = 10;
const GRASS: u8 = 11;
const ROCK: u8 = 12;
const ASPHALT: u8 = 13;
const WINDOW: u8 = 14;
const WATER: u8 = 16;
const LACQUER: u8 = 23;
/// The palette doubles as the material table.
fn surface_of(k: u32, scenery: bool) -> u8 {
    match k {
        0x214255 | 0x254458 | 0x184159 | 0x273846 | 0x112d32 => WINDOW,
        0xa85440 | 0x896062 | 0xad5438 | 0x904c39 | 0xc49474 | 0xab6449 | 0x975645 | 0xc4603d
        | 0xb49172 | 0xbda384 => BRICK,
        0x56505a | 0x454853 | 0x404851 | 0x494f54 | 0x41475a | 0x726b80 | 0x8a8488 => ASPHALT,
        0x77aa52 | 0x81b457 | 0x558b44 | 0xadcd62 | 0x629740 => GRASS,
        0x923c2c | 0xbc583b | 0xc76842 | 0xa9462a | 0xd96c42 | 0xb64d30 | 0xea8450 | 0xf7995e
        | 0x903729 | 0xc65d39 | 0xab492f | 0xe7804c | 0xac6948 | 0xa66143 => ROCK,
        0xe4a566 | 0xbb7244 | 0xe89452 | 0x6a4e39 | 0x603e26 | 0x67442e | 0xbb8851 | 0x524054 => {
            WOOD
        }
        0x99aebb | 0x94a0b1 | 0x91959c | 0x93aabe | 0xa0a7aa | 0x9caabd | 0x8996aa | 0x9ca9bb
        | 0x8daaa3 | 0x70938b | 0x9bb7a6 | 0x83949b | 0x92a1a6 => METAL,
        0x14202b => TINTED,
        0x428c9c | 0xb8efed | 0xc2f9ff => WATER,
        0xfff59b | 0xffffb9 | 0xfff6ba | 0xff2727 | 0xffd682 | 0xffdd84 | 0xffb038 | 0xff467d
        | 0xc08adf | 0xff3574 | 0xff8531 | 0xffce36 | 0x23efdf | 0x2595ff | 0x933dff => GLOWING,
        0x4a4740 | 0x565149 | 0x3f3d39 | 0x4e4a45 => STONE,
        k if scenery && !TEAM.contains(&k) && k != 0xffebcc && k != 0xe2383a => STONE,
        k if scenery && TEAM.contains(&k) => GLOWING,
        _ => PAINTED,
    }
}
struct Coat<'a> {
    mesh: &'a mut Mesh,
    old: Finish,
}
impl std::ops::Deref for Coat<'_> {
    type Target = Mesh;
    fn deref(&self) -> &Mesh {
        self.mesh
    }
}
impl std::ops::DerefMut for Coat<'_> {
    fn deref_mut(&mut self) -> &mut Mesh {
        self.mesh
    }
}
impl Drop for Coat<'_> {
    fn drop(&mut self) {
        self.mesh.2 = self.old;
    }
}
fn pt(v: V, y: f32) -> Pt {
    [v.0, y, v.1]
}
fn plus(a: Pt, b: Pt) -> Pt {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn stretch(vertices: &mut [f32], scale: f32) {
    for v in vertices.chunks_exact_mut(6) {
        v[0] *= scale;
        v[2] *= scale;
    }
}
#[test]
fn rigid_props_move_without_stretching() {
    let mut m = Mesh::default();
    m.bx([10., 1., 0.], [2., 2., 2.], PAINT);
    m.rigid([20., 0., 0.], |m| m.bx([20., 1., 0.], [2., 2., 2.], PAINT));
    m.bx([30., 1., 0.], [2., 2., 2.], PAINT);
    let n = m.0.len() / 3;
    m.scale_layout((0, 0), 4.);
    let width = |i: usize| {
        let x = m.0[i * n..(i + 1) * n].chunks_exact(6).map(|v| v[0]);
        (
            x.clone().fold(f32::MAX, f32::min),
            x.fold(f32::MIN, f32::max),
        )
    };
    assert_eq!(
        [width(0), width(1), width(2)],
        [(36., 44.), (78., 82.), (116., 124.)]
    );
}
impl Mesh {
    fn scale_layout(&mut self, (start, first): (usize, usize), scale: f32) {
        let mut done = start;
        for (range, at) in self.3.drain(..) {
            stretch(&mut self.0[done..range.start], scale);
            let k = scale.sqrt();
            for v in self.0[range.clone()].chunks_exact_mut(6) {
                v[0] = at[0] * scale + (v[0] - at[0]) * k;
                v[1] = at[1] + (v[1] - at[1]) * k;
                v[2] = at[2] * scale + (v[2] - at[2]) * k;
            }
            done = range.end;
        }
        stretch(&mut self.0[done..], scale);
        // Cover grows sideways only. Models follow it, and gain a little height
        // so that they are not squashed.
        let tall = 1. + (scale - 1.) * 0.35;
        for i in &mut self.1[first..] {
            // Cars fill their cover. Plants and lamps keep their proportions.
            let stretch = if i.model == Model::CAR {
                [scale, tall, scale]
            } else {
                [scale.sqrt(); 3]
            };
            for (row, k) in stretch.into_iter().enumerate() {
                for v in &mut i.data[row * 4..row * 4 + 3] {
                    *v *= k;
                }
            }
            i.data[3] *= scale;
            i.data[11] *= scale;
        }
    }
    fn mark(&self) -> (usize, usize) {
        (self.0.len(), self.1.len())
    }
    fn clear(&mut self) {
        self.0.clear();
        self.1.clear();
        self.3.clear();
    }
    /// Whatever `f` draws around `at` moves with the arena but is not stretched
    /// when it grows for King of the Hill. For figures and small props without
    /// cover of their own. Must not be nested.
    fn rigid(&mut self, at: Pt, f: impl FnOnce(&mut Self)) {
        let start = self.0.len();
        f(self);
        self.3.push((start..self.0.len(), at));
    }
    /// Emit light from whatever `f` draws.
    fn glow(&mut self, f: impl FnOnce(&mut Self)) {
        let old = std::mem::replace(&mut self.2, Finish::Glow);
        f(self);
        self.2 = old;
    }
    /// Until the result is dropped, scenery is painted metal instead of stone.
    fn coat(&mut self) -> Coat<'_> {
        let old = self.2;
        if old == Finish::Scenery {
            self.2 = Finish::Lacquer;
        }
        Coat { mesh: self, old }
    }
    fn tri(&mut self, a: Pt, b: Pt, c: Pt, k: u32, s: f32) {
        let color = [
            (k >> 16) as f32 * s / 255.,
            ((k >> 8) & 255) as f32 * s / 255.,
            // Eights added to blue choose the surface.
            (k & 255) as f32 * s / 255.
                + 8. * f32::from(match self.2 {
                    Finish::Glow => GLOWING,
                    Finish::Lacquer => match surface_of(k, true) {
                        STONE => LACQUER,
                        other => other,
                    },
                    finish => surface_of(k, finish == Finish::Scenery),
                }),
        ];
        for v in [a, b, c] {
            self.0.extend(v);
            self.0.extend(color)
        }
    }
    fn quad(&mut self, p: [Pt; 4], k: u32, s: f32) {
        self.tri(p[0], p[1], p[2], k, s);
        self.tri(p[0], p[2], p[3], k, s)
    }
    fn bx(&mut self, a: Pt, b: Pt, k: u32) {
        self.oriented(a, b, k, V(1., 0.))
    }
    fn oriented(&mut self, a: Pt, b: Pt, k: u32, d: V) {
        let u = d * (b[0] * 0.5);
        let v = V(-d.1, d.0) * (b[2] * 0.5);
        let h = b[1] * 0.5;
        let base = [u + v, v - u, (u + v) * -1., u - v];
        let least = b[0].min(b[1]).min(b[2]);
        let cut = if matches!(self.2, Finish::Scenery | Finish::Lacquer) && least > 0.1 {
            (least * 0.14).min(0.07)
        } else {
            0.
        };
        let lo = base.map(|p| plus(a, pt(p, -h)));
        if cut == 0. {
            let hi = base.map(|p| plus(a, pt(p, h)));
            self.quad(hi, k, 1.);
            for i in 0..4 {
                let j = (i + 1) % 4;
                self.quad([lo[i], lo[j], hi[j], hi[i]], k, 1.);
            }
            return;
        }
        // Rounded edges catch the light, as cast or carved parts do.
        let (du, dv) = (d * cut, V(-d.1, d.0) * cut);
        let along = [du * -1., dv * -1., du, dv];
        let at = |v: V, y: f32| plus(a, pt(v, y));
        let top: [Pt; 4] = std::array::from_fn(|i| at(base[i] + along[i] - along[(i + 3) % 4], h));
        self.quad(top, k, 1.);
        let low = h - cut;
        for i in 0..4 {
            let j = (i + 1) % 4;
            let (l, r) = (base[i] + along[i], base[j] - along[i]);
            let next = base[j] + along[j];
            self.quad([at(l, -h), at(r, -h), at(r, low), at(l, low)], k, 1.);
            self.quad([at(l, low), at(r, low), top[j], top[i]], k, 1.);
            self.quad([at(r, -h), at(next, -h), at(next, low), at(r, low)], k, 1.);
            self.tri(at(r, low), at(next, low), top[j], k, 1.);
        }
    }
    fn line(&mut self, a: V, b: V, y: f32, w: f32, k: u32) {
        let v = (b - a).unit();
        let r = V(v.1, -v.0) * (w * 0.5);
        self.quad([a + r, b + r, b - r, a - r].map(|p| pt(p, y)), k, 1.)
    }
    fn ring(&mut self, p: V, y: f32, r: f32, w: f32, k: u32, n: usize) {
        for i in 0..n {
            let v = |j| p + V(r, 0.).rot(j as f32 * std::f32::consts::TAU / n as f32);
            if self.2 == Finish::Scenery {
                self.line(v(i), v(i + 1), y, w, k)
            } else {
                self.glow(|m| m.line(v(i), v(i + 1), y, w, k))
            }
        }
    }
    fn drum(&mut self, p: V, y: f32, h: f32, r: f32, k: u32, n: usize) {
        let n = if self.2 == Finish::Scenery && r > 0.3 {
            n.max(28)
        } else {
            n
        };
        for i in 0..n {
            let v = |j| p + V(r, 0.).rot(j as f32 * std::f32::consts::TAU / n as f32);
            let (a, b) = (v(i), v(i + 1));
            self.tri(pt(p, y + h), pt(a, y + h), pt(b, y + h), k, 1.);
            self.quad([pt(a, y), pt(b, y), pt(b, y + h), pt(a, y + h)], k, 1.)
        }
    }
}
mod airlift;
mod arenas;
pub use arenas::{arena, scene};
mod clay;
mod cloth;
mod colorado;
mod comrade;
mod coors;
mod denver;
mod heroes;
pub use heroes::Star as Champion;
use heroes::Star;
mod joint;
mod mall;
mod models;
mod moves;
mod ragdoll;
mod red_rocks;
mod stages;
mod wash_park;
use models::{Look, Model, Pose};
mod wolf;
/// Seconds a character stays tinted after taking damage.
const FLASH: f32 = 0.4;
/// Draws a player with the marker on the ground that belongs to them.
fn fighter(
    m: &mut Mesh,
    marks: &mut Mesh,
    p: &Player,
    gait: &gait::Gait,
    act: models::Act,
    me: bool,
) {
    let c = tone(p.team);
    let q = p.p;
    if p.height == 0. && p.dead == 0 && (me || p.safe > 0) {
        m.ring(q, 0.055, 0.66, 0.06, if me { SELF } else { PAINT }, 36)
    }
    if p.height > 0. && p.dead == 0 {
        m.ring(
            q,
            if p.flying { 0.08 } else { p.height + 0.035 },
            0.64,
            0.05,
            c,
            24,
        );
    }
    if p.charge == READY && p.dead == 0 && p.down == 0 && p.hero > 0 {
        heroes::ready(m, p, act.t);
    }
    let start = m.mark();
    models::operator(m, p, gait, act);
    marks.trace(m, start, p, me);
    let up = p.height;
    if p.down > 0 && p.dead == 0 {
        // A medical cross floats over anyone who can still be saved.
        let y = up + 0.95 + 0.05 * (m.1.len() as f32).sin();
        m.glow(|m| {
            for size in [[0.32, 0.1, 0.1], [0.1, 0.32, 0.1]] {
                m.oriented(pt(q, y), size, 0xff5a4a, V(0.8, 0.6));
            }
        });
    } else if p.armor > 0 && p.dead == 0 && p.hero == 0 {
        // An armor plate shows on the back.
        m.oriented(
            pt(q - p.dir * 0.37, up + 0.88),
            [0.06, 0.2, 0.23],
            0xa0a7aa,
            p.dir,
        );
    }
}
mod gait;
mod gpu;
mod impact;
mod light;
mod mist;
mod splash;
use gpu::{Gpu, View};
use light::{Env, Light};
pub use mist::{Mist, track_mist};
// Settled marks never change. Append each once and let the GPU keep them, then
// skip expired vertices from the front until the buffer needs compacting.
#[derive(Default)]
struct Pools {
    mesh: Mesh,
    /// Mark tick and the end of its vertices, oldest first.
    ends: std::collections::VecDeque<(u32, usize)>,
    /// Leading floats already expired.
    start: usize,
    /// Floats already on the GPU, and the space reserved there.
    sent: usize,
    room: usize,
}
impl Pools {
    fn expire(&mut self, tick: u32) {
        while let Some(&(at, end)) = self.ends.front() {
            if tick.saturating_sub(at) < BLOOD {
                break;
            }
            self.start = end;
            self.ends.pop_front();
        }
    }
    fn compact(&mut self) {
        self.mesh.0.drain(..self.start);
        for (_, end) in &mut self.ends {
            *end -= self.start;
        }
        self.start = 0;
        self.sent = 0;
    }
    fn upload(&mut self, g: &Gl, batch: &Batch) {
        if self.sent == self.mesh.0.len() {
            return;
        }
        g.bind_buffer(Gl::ARRAY_BUFFER, Some(&batch.1));
        if self.mesh.0.len() > self.room {
            self.compact();
            self.room = (self.mesh.0.len() * 2).max(1 << 18);
            g.buffer_data_with_i32(Gl::ARRAY_BUFFER, self.room as i32 * 4, Gl::DYNAMIC_DRAW);
        }
        // Buffer data is copied synchronously before any further Wasm allocations.
        unsafe {
            let view = js_sys::Float32Array::view(&self.mesh.0[self.sent..]);
            g.buffer_sub_data_with_i32_and_array_buffer_view(
                Gl::ARRAY_BUFFER,
                self.sent as i32 * 4,
                &view,
            );
        }
        self.sent = self.mesh.0.len();
    }
    fn draw(&self, g: &Gl, batch: &Batch) {
        let (first, end) = (self.start / 6, self.sent / 6);
        if end > first {
            g.bind_vertex_array(Some(&batch.0));
            g.draw_arrays(Gl::TRIANGLES, first as i32, (end - first) as i32);
        }
    }
}
#[test]
fn expired_marks_leave_the_buffer_in_order() {
    let mut pools = Pools::default();
    for i in 0..4u32 {
        pools.mesh.0.extend([i as f32; 18]);
        pools.ends.push_back((i * HZ, pools.mesh.0.len()));
    }
    pools.expire(BLOOD - 1);
    assert_eq!(pools.start, 0);
    pools.expire(BLOOD + HZ);
    assert_eq!((pools.start, pools.ends.len()), (36, 2));
    pools.compact();
    assert_eq!(pools.mesh.0.len(), 36);
    assert_eq!(pools.mesh.0[0], 2.);
    assert_eq!(pools.ends, [(2 * HZ, 18), (3 * HZ, 36)]);
}
struct Batch(WebGlVertexArrayObject, WebGlBuffer, i32);
impl Batch {
    fn new(g: &Gl) -> Self {
        let vao = g.create_vertex_array().unwrap();
        g.bind_vertex_array(Some(&vao));
        let b = g.create_buffer().unwrap();
        g.bind_buffer(Gl::ARRAY_BUFFER, Some(&b));
        for i in 0..2 {
            g.enable_vertex_attrib_array(i);
            g.vertex_attrib_pointer_with_i32(i, 3, Gl::FLOAT, false, 24, i as i32 * 12)
        }
        Self(vao, b, 0)
    }
    /// Send again only what changed. The length must be the same.
    fn patch(&self, g: &Gl, m: &Mesh, changed: &[std::ops::Range<usize>]) {
        g.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.1));
        for range in changed {
            // Buffer data is copied synchronously before any further Wasm allocations.
            unsafe {
                let view = js_sys::Float32Array::view(&m.0[range.clone()]);
                g.buffer_sub_data_with_i32_and_array_buffer_view(
                    Gl::ARRAY_BUFFER,
                    range.start as i32 * 4,
                    &view,
                );
            }
        }
    }
    fn send(&mut self, g: &Gl, m: &Mesh) {
        g.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.1));
        self.2 = (m.0.len() / 6) as i32;
        // Buffer data is copied synchronously before any further Wasm allocations.
        unsafe {
            let view = js_sys::Float32Array::view(&m.0);
            g.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &view, Gl::DYNAMIC_DRAW);
        }
    }
    fn draw(&self, g: &Gl) {
        g.bind_vertex_array(Some(&self.0));
        g.draw_arrays(Gl::TRIANGLES, 0, self.2)
    }
}
pub struct Render {
    gpu: Gpu,
    /// What the scenery was built for: arena, size and your team.
    level: Option<(Level, bool, usize)>,
    env: Env,
    fixed: Vec<Light>,
    /// How far from the plane in focus things must stay sharp, and when that was worked out.
    deep: (f32, f32),
    pools: Pools,
    count: usize,
    walls: Vec<Cover>,
    /// The arena as it stands, and what was blown out of it.
    scenery: Mesh,
    scars: scars::Scars,
    ruins: Vec<wreck::Ruin>,
    /// Works out how light bounces around here, a little in every frame.
    bounce: Option<Box<bounce::Bounce>>,
    gaits: Vec<gait::Gait>,
    water: splash::Water,
    m: Mesh,
    puffs: Mesh,
    /// Every living fighter again, in the color of the outline.
    marks: Mesh,
    /// Where everybody is and which way they go, for motion blur.
    moves: Mesh,
    /// Where the camera was and when.
    eye: (V, f32),
    /// The player can turn motion blur off.
    pub blur: bool,
}
/// Seconds that the shutter stays open.
const SHUTTER: f32 = 1. / 60.;
/// How far something moves while the shutter is open. Jumps to another place, such as a
/// new life, are no movement.
fn travel(step: V, dt: f32) -> V {
    let way = step * (SHUTTER / dt.max(0.004));
    if way.len() > 0.7 { V(0., 0.) } else { way }
}
impl Mesh {
    /// Copies what `from` gained since `start`, in the one color that the outline
    /// around `p` will have. The dead get none.
    fn trace(&mut self, from: &Mesh, start: (usize, usize), p: &Player, me: bool) {
        if p.dead > 0 {
            return;
        }
        // Your ring is green, but as an outline that comes too close to amber.
        let k = if me { 0xffffff } else { tone(p.team) };
        let k = [16, 8, 0].map(|shift| (k >> shift & 255) as f32 / 255.);
        for v in from.0[start.0..].chunks_exact(6) {
            self.0.extend([v[0], v[1], v[2], k[0], k[1], k[2]]);
        }
        for i in &from.1[start.1..] {
            let mut data = i.data;
            data[12..15].copy_from_slice(&k);
            self.1.push(models::Instance {
                model: i.model,
                clay: i.clay,
                data,
            });
        }
    }
}
/// The whole arena, undamaged, in world units, and the lights that belong to it.
fn scenery(s: &State) -> (Mesh, Vec<Light>) {
    let (layout, unit) = s.plan();
    let built = scene(s.level, s.hill);
    let mut scene = match (built, s.level) {
        (Some(b), level) => arenas::build(level, b, &layout, s.hill),
        (_, Level::Mall) => mall::build(&layout),
        (_, Level::Denver) => denver::plaza(&layout),
        (_, level) => colorado::build(level, &layout),
    };
    let lamps = street::dress(&mut scene, &layout, s.level);
    scene.scale_layout((0, 0), unit);
    let lamps: Vec<_> = lamps.into_iter().map(|p| p * unit).collect();
    let lights = light::fixed(s, &lamps, built.map(|b| b.signs));
    (scene, lights)
}
impl Render {
    /// Take down what explosives have destroyed since the last frame.
    fn demolish(&mut self, s: &State) {
        let known = |w: &Wreck| self.ruins.iter().any(|r| (r.at, r.tick) == (w.at, w.tick));
        let fresh: Vec<_> = s
            .wrecks
            .iter()
            .filter(|w| w.gone() && !known(w))
            .copied()
            .collect();
        if fresh.is_empty() {
            return;
        }
        self.walls = s.walls();
        let models = self.scenery.1.len();
        for w in fresh {
            let parts = s.wrecked(&w);
            if parts.is_empty() {
                continue;
            }
            self.scars.remove(&parts);
            let mut ruin = wreck::Ruin::new(w.at, w.tick, parts);
            let changed = ruin.cut(&mut self.scenery, (0, 0), &self.walls);
            self.gpu.patch(&self.scenery, &changed);
            self.fixed
                .retain(|l| !ruin.covers(V(l.at[0], l.at[2]), 0.3));
            self.ruins.push(ruin);
        }
        if self.scenery.1.len() != models {
            self.gpu.load_props(&mut self.scenery);
        }
        self.rebound(s);
        // Blood on a lost roof belongs on the ground now.
        self.count = 0;
        self.pools = Pools::default();
    }
    fn rebound(&mut self, s: &State) {
        let b = bounce::Bounce::new(s.half(), &self.env, &self.fixed);
        self.bounce = Some(Box::new(b));
    }
    pub fn new(canvas: &HtmlCanvasElement) -> Self {
        let opts = js_sys::Object::new();
        for key in ["alpha", "antialias", "depth"] {
            js_sys::Reflect::set(&opts, &key.into(), &false.into()).unwrap();
        }
        js_sys::Reflect::set(&opts, &"powerPreference".into(), &"high-performance".into()).unwrap();
        let g = canvas
            .get_context_with_context_options("webgl2", &opts)
            .unwrap()
            .expect("WebGL 2 required")
            .dyn_into::<Gl>()
            .unwrap();
        Self {
            gpu: Gpu::new(g),
            level: None,
            env: Env::of(Level::Mall),
            fixed: vec![],
            deep: (0., 0.),
            pools: Pools::default(),
            count: 0,
            walls: vec![],
            scenery: Mesh::default(),
            scars: Default::default(),
            ruins: vec![],
            bounce: None,
            gaits: vec![],
            water: splash::Water::default(),
            m: Mesh::default(),
            puffs: Mesh::default(),
            marks: Mesh::default(),
            moves: Mesh::default(),
            eye: (V(0., 0.), 0.),
            blur: true,
        }
    }
    /// Mirrors and soft shadows cost the most, see [`crate::pace`].
    pub fn rich(&mut self, on: bool) {
        self.gpu.rich = on;
    }
    /// Give up some detail on a machine that cannot keep pace.
    pub fn simplify(&mut self) {
        self.gpu.full = false;
    }
    pub fn frame(
        &mut self,
        s: &State,
        cam: V,
        span: V,
        t: f32,
        sub_tick: f32,
        id: u32,
        shells: &[Shell],
        stains: &[Stain],
        trails: &[Trail],
        mists: &[Mist],
    ) {
        let built_for = Some((s.level, s.hill, MINE.load(Relaxed)));
        // A new round puts everything back.
        let rebuilt = self.ruins.iter().any(|r| {
            !s.wrecks
                .iter()
                .any(|w| w.gone() && (w.at, w.tick) == (r.at, r.tick))
        });
        if self.level != built_for || rebuilt {
            if self.level.map(|l| (l.0, l.1)) != Some((s.level, s.hill)) {
                self.gpu.forget();
                self.scars = Default::default();
            }
            self.level = built_for;
            self.walls = s.walls();
            self.count = 0;
            self.pools = Pools::default();
            self.env = Env::of(s.level);
            self.ruins.clear();
            (self.scenery, self.fixed) = scenery(s);
            self.water = splash::Water::new(s, &self.scenery, &self.walls);
            self.gpu.load(&mut self.scenery, s.level, self.env.wet);
            self.rebound(s);
        }
        self.demolish(s);
        let cap = if !self.gpu.full {
            24
        } else if self.gpu.rich {
            scars::LIMIT
        } else {
            64
        };
        self.scars
            .update(s, &self.walls, &self.water, t, cap, cam, span);
        if let Some(b) = &mut self.bounce {
            // Whoever plays needs the time for other things.
            let end = crate::now() + if id == 0 { 0.006 } else { 0.0025 };
            if let Some(v) = b.work(&self.scenery, &|| crate::now() >= end) {
                self.gpu.bounce(&v, t);
                self.bounce = None;
            }
        }
        let m = &mut self.m;
        m.clear();
        let puffs = &mut self.puffs;
        puffs.clear();
        let marks = &mut self.marks;
        marks.clear();
        self.moves.clear();
        let visible = |p: V, pad: f32| {
            let q = screen(p - cam, 0.);
            q.0.abs() < span.0 * 0.5 + pad && q.1.abs() < span.1 * 0.5 + pad
        };
        let settled = stains.partition_point(|b| s.tick.saturating_sub(b.tick) >= RESPAWN);
        if self.count != settled {
            if settled < self.count {
                self.count = 0;
                self.pools = Pools::default();
            }
            for b in &stains[self.count..settled] {
                let mesh = &mut self.pools.mesh;
                impact::paint(mesh, b, 2., &self.walls);
                if b.point_blank || explosive(b.weapon) {
                    impact::scatter(mesh, b, 2., &self.walls);
                }
                let end = mesh.0.len();
                self.pools.ends.push_back((b.tick, end));
            }
            self.count = settled;
        }
        self.pools.expire(s.tick);
        self.pools.upload(self.gpu.gl(), &self.gpu.blood);
        for b in &stains[settled..] {
            let age = s.tick.saturating_sub(b.tick) as f32 / HZ as f32;
            impact::paint(m, b, age, &self.walls);
            if (b.point_blank || explosive(b.weapon)) && visible(b.p, 10.) {
                impact::scatter(m, b, age, &self.walls);
            }
        }
        for r in &self.ruins {
            if visible(r.parts[0].0, 9.) {
                let age = (s.tick.saturating_sub(r.tick) as f32 + sub_tick) / HZ as f32;
                r.draw(m, puffs, &self.walls, age, t);
            }
        }
        for w in s.wrecks.iter().filter(|w| !w.gone()) {
            let parts = s.wrecked(w);
            if parts.first().is_some_and(|c| visible(c.0, 6.)) {
                wreck::damaged(puffs, &parts, t);
            }
        }
        for shell in shells {
            if visible(shell.p, 8.) {
                shell.draw(m, t);
            }
        }
        for d in &s.drops {
            if d.timer > 0 || !visible(d.p, 2.) {
                continue;
            }
            models::pickup(m, d, t);
            if d.kind == STAR_KIND {
                effects::sparkle(puffs, d.p, 0.2, 1.25, 3.2, t);
            }
        }
        if s.hill && s.tick <= FLIGHT {
            let (q, f) = s.flight();
            let at = s.players.iter().find(|p| p.aboard).map_or(q, |a| a.p);
            airlift::plane(m, at, f, t);
        }
        let crowd = s.players.len().max(self.gaits.len());
        self.gaits.resize_with(crowd, Default::default);
        // Whoever leaves moves everyone after them up the list.
        for (i, p) in s.players.iter().enumerate() {
            if self.gaits[i].id != p.id
                && let Some(j) = self.gaits[i..].iter().position(|g| g.id == p.id)
            {
                self.gaits.swap(i, i + j);
            }
        }
        self.gaits.truncate(s.players.len());
        for (p, gait) in s.players.iter().zip(&mut self.gaits) {
            gait.follow(p, models::size_of(p), t, &self.walls);
            if p.aboard {
                continue;
            }
            if p.chute {
                airlift::canopy(m, p);
            }
            if s.hill && p.dead == 1 {
                continue;
            }
            // Blown to pieces, except a boss, who always gets to fall.
            if p.dead > 0 && !p.role.is_boss() && p.in_bits() {
                continue;
            }
            if p.role.is_target() && p.dead > 0 {
                continue;
            }
            if visible(p.p, 3. + p.height) {
                let way = gait.speed() * SHUTTER;
                if p.dead == 0 && way.len() > 0.01 {
                    let start = self.moves.0.len();
                    let tall = p.role.figure().tall;
                    puff(&mut self.moves, p.p, p.height + tall * 0.5, tall * 0.8, 1.);
                    for v in self.moves.0[start..].chunks_exact_mut(6) {
                        v[3..].copy_from_slice(&[way.0, 0., way.1]);
                    }
                }
                let age = (s.tick as f32 + sub_tick - p.hurt as f32) / HZ as f32;
                let hurt = if p.hurt > 0 {
                    (1. - age / FLASH).clamp(0., 1.)
                } else {
                    0.
                };
                let kick = s
                    .shots
                    .iter()
                    .filter(|b| b.owner == p.id && matches!(b.kind, 2..=4 | FLAME | SAW))
                    .map(|b| match b.kind {
                        2 => b.time as f32 / 3.,
                        3 => 2.2 * b.time as f32 / 3.,
                        FLAME | SAW => 0.3 + 0.15 * (t * 60.).sin(),
                        _ => 0.6,
                    })
                    .fold(0., f32::max);
                let toss = s
                    .shots
                    .iter()
                    .filter(|b| b.owner == p.id && b.kind == 5)
                    .map(|b| {
                        let age = GRENADE.saturating_sub(b.time) as f32 + sub_tick;
                        (1. - age / (0.45 * HZ as f32)).clamp(0., 1.)
                    })
                    .fold(0., f32::max);
                let act = models::Act {
                    t,
                    toss,
                    kick,
                    hurt,
                    star: None,
                    bell: s
                        .shots
                        .iter()
                        .find(|b| b.kind == KETTLEBELL && b.owner == p.id && p.dead == 0)
                        .map(|b| b.size),
                    cape: gait.cape(),
                };
                if p.burn > 0 {
                    effects::burning(puffs, p, t);
                }
                if let Some(cut) = models::cut_of(p) {
                    effects::gore(puffs, p, cut, sub_tick);
                }
                let since = |tick: u32| (s.tick as f32 + sub_tick - tick as f32) / HZ as f32;
                effects::crit(m, puffs, p, since(p.weak));
                effects::stab(m, puffs, p, since(p.back));
                if let Some(level) = p.role.level() {
                    let start = m.mark();
                    if (stages::show(level).figure)(m, puffs, p, &act) {
                        if !p.role.is_target() {
                            marks.trace(m, start, p, false);
                        }
                        continue;
                    }
                }
                fighter(m, marks, p, gait, act, id == p.id);
                if p.power > 0 {
                    effects::sparkle(puffs, p.p, p.height, 0.8, 2.4, t);
                }
                if p.flying && p.dead == 0 {
                    for (i, at) in models::nozzles(p).into_iter().enumerate() {
                        jet(puffs, at, t + i as f32 * 0.31);
                    }
                }
            }
        }
        if s.coop.is_some() {
            (stages::show(s.level).scene)(m, puffs, s, t);
        }
        for b in &s.shots {
            if signature(b.kind).is_some() {
                if visible(b.end, b.size + 5.) || (b.kind != ROCKET && visible(b.p, b.size + 5.)) {
                    let by = s.players.iter().find(|p| p.id == b.owner);
                    moves::draw(m, puffs, b, by, sub_tick, t);
                }
                continue;
            }
            // Rings and lanes can cross the screen from far outside it.
            if !matches!(b.kind, SHOCKWAVE | BEAM)
                && !visible(b.end, RAID_RADIUS)
                && (b.kind >= 5 && arsenal::issue(b.kind).is_none() || !visible(b.p, 30.))
            {
                continue;
            }
            if matches!(b.kind, LOB | STRIKE | BEAM) {
                stages::attack(m, puffs, s.level, b, sub_tick, t);
                continue;
            }
            effects::shot(m, puffs, &self.walls, b, sub_tick, t);
        }
        if s.level == Level::MeowWolf && !s.hill {
            let start = m.mark();
            wolf::traffic(
                m,
                (s.tick as f32 + sub_tick) / HZ as f32,
                cam * (1. / s.scale()),
                span * (1. / s.scale()),
            );
            m.scale_layout(start, s.scale());
        }
        // Favor recent shots under heavy fire. One quad has six vertices of six floats.
        let budget = if self.gpu.rich && self.gpu.full {
            1536
        } else {
            384
        };
        let end = puffs.0.len() + budget * 36;
        for trail in trails.iter().rev() {
            if puffs.0.len() >= end {
                break;
            }
            if visible(
                if trail.shot.kind == 7 {
                    trail.shot.end
                } else {
                    trail.shot.p
                },
                match trail.shot.kind {
                    2 | 3 => 5.,
                    7 if trail.shot.p.0 < RAID_RADIUS => 9.,
                    7 => 18.,
                    _ => 34.,
                },
            ) {
                trail.draw(puffs, t);
                puffs.0.truncate(end);
            }
        }
        for mist in mists {
            if visible(mist.p(), 6.) {
                mist.draw(puffs, t);
            }
        }
        let mut fixed = self.fixed.clone();
        if let Some(b) = scene(s.level, s.hill) {
            let start = m.mark();
            (b.live)(m, &mut fixed, t);
            m.scale_layout(start, SCALE);
            for l in &mut fixed[self.fixed.len()..] {
                l.at[0] *= SCALE;
                l.at[2] *= SCALE;
            }
            // Moving parts and lights go with what they were attached to.
            for r in self.ruins.iter_mut().filter(|r| visible(r.parts[0].0, 9.)) {
                r.cut(m, start, &self.walls);
                fixed.retain(|l| !r.covers(V(l.at[0], l.at[2]), 0.3));
            }
        }
        self.water.draw(puffs, s, sub_tick, id, visible);
        if s.level == Level::Tennyson {
            let (q, top) = arenas::tennyson::chimney(s.hill);
            if visible(q, 6.) {
                effects::chimney(puffs, q, top, t);
            }
        }
        effects::motes(puffs, cam, span, t, arenas::leafy(s.level));
        let mut glows = light::fight(s, sub_tick, t);
        // You carry a little light of your own.
        if let Some(p) = s.players.iter().find(|p| p.id == id && p.dead == 0) {
            glows.insert(
                0,
                Light {
                    casts: false,
                    ..light::light(p.p, p.height + 3.4, 12., 0xffdcb0, 11.)
                },
            );
        }
        let lights = light::choose(glows, &fixed, cam, span);
        let focus = s
            .players
            .iter()
            .find(|p| p.id == id)
            .map_or(if id == 0 { 3. } else { 1. }, |p| p.height + 1.);
        // Bosses are far taller than the players the lens looks at.
        let deep = s
            .players
            .iter()
            .filter(|p| matches!(p.role, Role::Boss(_) | Role::Elite(_)))
            .filter(|p| visible(p.p, p.role.figure().tall))
            .map(|p| reach(p, cam, focus))
            .fold(0., f32::max);
        let ease = 1. - (-(t - self.deep.1).clamp(0., 0.1) * 6.).exp();
        self.deep = (self.deep.0 + (deep - self.deep.0) * ease, t);
        let pan = travel(cam - self.eye.0, t - self.eye.1);
        self.eye = (cam, t);
        let view = View {
            cam,
            span,
            time: t,
            tick: s.tick as f32 + sub_tick,
            zone: if s.hill && id != 0 {
                s.zone()
            } else {
                V(0., 0.)
            },
            cutaway: id != 0,
            env: &self.env,
            lights: &lights,
            focus,
            deep: self.deep.0,
            rings: &self.water.rings,
            mirror: self.env.wet > 0. || self.water.in_sight(cam, span),
            pan: self.blur.then_some(pan),
            moves: &self.moves,
            studio: false,
        };
        self.gpu
            .frame(&view, m, puffs, marks, &self.pools, &self.scars.instances);
    }
    /// The champion screen: one figure, close enough to laugh at.
    pub fn studio(&mut self, star: &Star, wh: V, t: f32) {
        let (m, puffs, marks) = (&mut self.m, &mut self.puffs, &mut self.marks);
        m.clear();
        puffs.clear();
        marks.clear();
        let (view, env) = heroes::pose(m, star, wh, t);
        let lights = heroes::lamps(star, &view, t);
        heroes::smoulder(puffs, star, &view, t);
        self.gpu.frame(
            &View {
                env: &env,
                lights: &lights,
                ..view
            },
            m,
            puffs,
            marks,
            &Pools::default(),
            &[],
        );
    }
    /// Sculpts a little ahead, while there is nothing better to do.
    pub fn rehearse(&mut self, seconds: f32) {
        self.gpu.rehearse(seconds);
    }
    #[cfg(feature = "atelier")]
    pub fn resculpt(&mut self, src: &str) {
        self.gpu.resculpt(src);
    }
}
mod bounce;
mod effects;
mod lamps;
mod scars;
mod street;
mod wreck;
/// Offsets on local x that pick a particle kind in puff.vert.
const BLOODY: f32 = 8.;
const FIERY: f32 = 16.;
const SPARK: f32 = 24.;
const LEAFY: f32 = 48.;
const DUST: f32 = 56.;
fn particle(m: &mut Mesh, center: V, y: f32, r: f32, strength: f32, kind: f32) {
    let start = m.0.len();
    puff(m, center, y, r, strength);
    for v in m.0[start..].chunks_exact_mut(6) {
        v[3] += kind;
    }
}
fn jet(m: &mut Mesh, at: Pt, t: f32) {
    let q = V(at[0], at[2]);
    for i in 0..7 {
        let u = (t * 5. + i as f32 / 7.).fract();
        let sway = V((t * 31. + i as f32).sin(), (t * 27. + i as f32 * 2.).cos()) * (0.07 * u);
        particle(
            m,
            q + sway,
            at[1] - u * 0.95,
            0.11 + 0.1 * u,
            0.95 * (1. - u),
            FIERY,
        );
    }
    particle(m, q, at[1] - 0.12, 0.3, 0.5, SPARK);
}

#[derive(Clone, Copy, PartialEq)]
enum Casing {
    Bullet,
    Shotgun,
    /// The ring and rod out of a grenade.
    Pin,
}
/// Something small that a weapon throws out. It bounces and then lies around.
pub struct Shell {
    p: V,
    velocity: V,
    h: f32,
    up: f32,
    born: f32,
    kind: Casing,
    pub expires: f32,
}
impl Shell {
    fn pose(&self, time: f32) -> (V, f32, f32) {
        let mut dt = (time - self.born).max(0.);
        let mut p = self.p;
        let mut v = self.velocity;
        let mut up = self.up;
        let mut h = self.h;
        let mut spin = self.velocity.0 * 9.;
        for _ in 0..3 {
            let impact = (up * up + 36. * h).sqrt();
            let flight = (up + impact) / 18.;
            let t = dt.min(flight);
            p = p + v * t;
            spin += t * up * 6.;
            if dt < flight {
                return (p, h + t * (up - 9. * t), spin);
            }
            h = 0.;
            dt -= flight;
            v = v * 0.48;
            up = impact * 0.34;
        }
        (p, 0., spin)
    }
    fn draw(&self, m: &mut Mesh, t: f32) {
        if t < self.born {
            return;
        }
        let (q, h, spin) = self.pose(t);
        if self.kind == Casing::Pin {
            return models::pin(m, q, h, spin);
        }
        let shotgun = self.kind == Casing::Shotgun;
        let (len, w, color) = if shotgun {
            (0.22, 0.1, 0xff3423)
        } else {
            (0.16, 0.06, 0xffc446)
        };
        let axis = V(len, 0.).rot(spin);
        let y = 0.062 + h;
        m.line(q - axis * 0.55, q + axis * 0.55, 0.052, w * 1.3, DARK);
        if h > 0. {
            m.oriented(pt(q, y), [len, w, w], color, axis.unit());
        } else {
            m.line(q - axis * 0.5, q + axis * 0.5, y, w, color);
        }
        m.line(
            q - axis * 0.52,
            q - axis * 0.23,
            y + w * 0.51,
            w * 1.1,
            if shotgun { GOLD } else { 0xffeb9d },
        );
    }
}
pub fn eject(shells: &mut Vec<Shell>, s: &State, prev: u32, time: f32, me: u32) -> bool {
    let mut kick = false;
    let mut last = None;
    for b in &s.shots {
        let fresh = match b.kind {
            2 | 3 => 3,
            5 => GRENADE,
            _ => continue,
        };
        let tick = s.tick.saturating_sub(fresh.saturating_sub(b.time));
        if tick <= prev || last == Some((b.owner, tick)) {
            continue;
        }
        // A shotgun blast has eight contiguous pellet traces but only one hull.
        last = Some((b.owner, tick));
        let shotgun = b.kind == 3;
        kick |= shotgun && b.owner == me;
        let f = (b.end - b.p).unit();
        let side = V(-f.1, f.0);
        let jitter = (tick as f32 * 13.7 + b.owner as f32 * 2.39).sin();
        let born = time + if shotgun { 0.22 } else { 0. };
        let mut shell = if b.kind == 5 {
            // Off to the side of the free hand, high enough to catch the eye.
            Shell {
                p: b.p + f * 0.35 - side * 0.45,
                velocity: side * (-3.4 + jitter * 0.4) + f * (0.5 * jitter),
                h: b.start_h + 1.45,
                up: 5. + jitter * 0.5,
                born,
                kind: Casing::Pin,
                expires: 0.,
            }
        } else {
            Shell {
                p: b.p + f * 0.55 + side * 0.18,
                velocity: side * (2.7 + jitter * 0.6) - f * (1.6 - jitter),
                h: b.start_h + 1.1,
                up: 3.2 + jitter,
                born,
                kind: if shotgun {
                    Casing::Shotgun
                } else {
                    Casing::Bullet
                },
                expires: 0.,
            }
        };
        let impact = (shell.up * shell.up + 36. * shell.h).sqrt();
        shell.expires = born + 30. + (shell.up + impact * (1. + 2. * (0.34 + 0.34 * 0.34))) / 18.;
        shells.push(shell);
    }
    kick
}
#[test]
fn casing_bounces_then_rests() {
    let mut s = State {
        tick: 10,
        ..Default::default()
    };
    let shot = Shot {
        p: V(0., 0.),
        end: V(2., 0.),
        start_h: 0.,
        end_h: 0.,
        time: 3,
        owner: 1,
        team: 0,
        kind: 3,
        ..Default::default()
    };
    s.shots = vec![shot; 8];
    let mut v = vec![];
    assert!(eject(&mut v, &s, 8, 0., 1));
    assert!(!eject(&mut v, &s, 10, 0., 1));
    assert_eq!(v.len(), 1);
    let x = &v[0];
    let hit = x.born + (x.up + (x.up * x.up + 36. * x.h).sqrt()) / 18.;
    assert!(x.pose(hit).1.abs() < 0.001 && x.pose(hit + 0.08).1 > 0.);
    assert_eq!(x.pose(x.expires - 30. + 0.001).1, 0.);
    assert_eq!((x.pose(3.).0 - x.pose(30.).0).len(), 0.);
}

pub struct Trail {
    shot: Shot,
    impact_tick: u32,
    impact: f32,
}
fn puff(m: &mut Mesh, center: V, y: f32, r: f32, alpha: f32) {
    if alpha <= 0. {
        return;
    }
    for (x, z) in [
        (-1., -1.),
        (1., -1.),
        (1., 1.),
        (-1., -1.),
        (1., 1.),
        (-1., 1.),
    ] {
        let q = center + V(0.8 * x + 0.6 * z * S, 0.6 * x - 0.8 * z * S) * r;
        m.0.extend([q.0, y + z * C * r, q.1, x, z, -alpha]);
    }
}
fn lifetime(b: &Shot) -> f32 {
    match b.kind {
        2 => 0.42,
        3 => 0.76,
        7 if b.p.0 >= RAID_RADIUS => 7.,
        7 => effects::COLUMN,
        _ => 5.,
    }
}
pub fn track_smoke(trails: &mut Vec<Trail>, s: &State, now: f32) {
    trails.retain(|b| now - b.impact < lifetime(&b.shot));
    for b in s.shots.iter().rev().take(512).rev() {
        let dt = match b.kind {
            2 | 3 => b.time as i32 - 3,
            4 | 5 => b.time as i32,
            7 => b.time as i32 - 14,
            _ => continue,
        };
        let tick = s.tick.saturating_add_signed(dt);
        if !trails
            .iter()
            .rev()
            .any(|x| x.shot.owner == b.owner && x.impact_tick == tick && b.kind == x.shot.kind)
        {
            if trails.len() == 512 {
                trails.remove(0);
            }
            trails.push(Trail {
                shot: *b,
                impact_tick: tick,
                impact: now + dt as f32 / HZ as f32,
            });
        }
    }
}
impl Trail {
    fn draw(&self, m: &mut Mesh, t: f32) {
        let b = &self.shot;
        let age = t - self.impact;
        let duration = lifetime(b);
        if age >= duration {
            return;
        }
        if b.kind == 7 && b.p.0 < RAID_RADIUS {
            effects::column(m, b, age, self.impact_tick);
            return;
        }
        if b.kind == 7 {
            // Rings of rolling smoke from the strike, then wind and buoyancy.
            for j in 0..82 {
                let a = j as f32 * 2.4;
                let f = (j as f32 / 82.).sqrt();
                let life = age - 0.43 * f;
                if life <= 0. {
                    continue;
                }
                let expand = (life * 1.5).min(1.).sqrt();
                let q = b.end + V(f * 9.3 * expand, 0.).rot(a) + V(0.32, 0.17 * a.cos()) * life;
                let h = b.end_h + 0.55 + (0.55 + 0.23 * (a * 3.).cos()) * life;
                let size = (1.9 + 0.54 * a.sin() + 0.19 * life) * expand;
                puff(m, q, h, size, 0.48 * (1. - age / duration).powi(3));
            }
            return;
        }
        if b.kind == 2 || b.kind == 3 || b.kind == 4 {
            let (barrel, width, seconds) = match b.kind {
                2 => (1.4, 0.23, 0.42),
                3 => (1.25, 0.42, 0.76),
                _ => (1.4, 0.55, 0.91),
            };
            let life = if b.kind == 4 {
                age + ((b.end - b.p).len() * 1.4).floor() / HZ as f32 + 2. / HZ as f32
            } else {
                age
            };
            if life >= 0. && life < seconds {
                let f = (b.end - b.p).unit();
                let side = V(-f.1, f.0);
                for j in 0..4 {
                    let a = j as f32 * 2.4 + self.impact_tick as f32;
                    let u = life / seconds;
                    let q = b.p
                        + f * (barrel + u * (0.85 + 0.48 * a.cos()))
                        + side * (0.15 + u * width * a.sin());
                    puff(
                        m,
                        q,
                        b.start_h + 1.18 + u * (0.52 + 0.2 * a.sin()),
                        width * (0.57 + u),
                        0.45 * (1. - u),
                    );
                }
            }
            if b.kind != 4 {
                return;
            }
        }
        let rocket = b.kind == 4;
        let dist = (b.end - b.p).len();
        let duration = if rocket {
            (dist * 1.4).floor() + 2.
        } else {
            42.
        } / HZ as f32;
        let n = if rocket {
            (dist * 2.).ceil().min(58.) as u32 + 2
        } else {
            26
        };
        for j in 0..=n {
            let u = 1. - j as f32 / n as f32;
            let life = age + duration * u;
            if life < 0. {
                break;
            }
            let seed = (j as f32 * 2.41 + b.p.0) * 1.73;
            let wind = if rocket {
                V(0.09, 0.04) * life
            } else {
                V(0., 0.)
            };
            let drift = (V(0.16 + 0.05 * seed.sin(), 0.09 * seed.cos()) + wind) * life;
            let center = b.end + (b.p - b.end) * u + drift;
            let h = b.start_h * u
                + b.end_h * (1. - u)
                + if rocket { 1. } else { 0.3 + 14. * u * (1. - u) };
            let y = h + life * (if rocket { 0.19 } else { 0.29 } + 0.08 * seed.sin());
            let r = (if rocket { 0.32 } else { 0.23 } + life * 0.22) * (1. + 0.15 * seed.cos());
            let alpha =
                (1. - age.max(0.) / 5.) * (if rocket { 0.53 } else { 0.39 }) / (1. + life * 0.53);
            effects::smoke(m, center, y, r, alpha, life / 5.);
        }
    }
}
#[test]
fn five_second_trails() {
    let mut s = State {
        tick: 20,
        ..Default::default()
    };
    for kind in [4, 5, 6] {
        s.shots.push(Shot {
            p: V(0., 0.),
            end: V(8., 3.),
            start_h: 2.,
            end_h: 0.,
            time: 15,
            owner: kind as u32,
            team: 0,
            kind,
            ..Default::default()
        });
    }
    let mut trails = vec![];
    track_smoke(&mut trails, &s, 1.);
    track_smoke(&mut trails, &s, 1.);
    assert_eq!(trails.len(), 2);
    s.shots.clear();
    track_smoke(&mut trails, &s, 6.49);
    assert_eq!(trails.len(), 2);
    track_smoke(&mut trails, &s, 6.5);
    assert!(trails.is_empty());
}

#[test]
fn smoke_sizes_and_lifetimes() {
    let mut s = State {
        tick: 50,
        ..Default::default()
    };
    let shot = Shot {
        p: V(0., 0.),
        end: V(5., 0.),
        start_h: 0.,
        end_h: 0.,
        time: 3,
        owner: 1,
        team: 0,
        kind: 3,
        ..Default::default()
    };
    s.shots = vec![shot; 8];
    let mut v = vec![];
    track_smoke(&mut v, &s, 1.);
    assert_eq!(v.len(), 1);
    let mut m = Mesh::default();
    v[0].draw(&mut m, 1.2);
    let muzzle = m.0.len();
    assert!(muzzle > 0);
    s.shots = vec![Shot {
        kind: 7,
        p: V(RAID_RADIUS, 0.),
        time: 14,
        ..shot
    }];
    track_smoke(&mut v, &s, 2.);
    assert_eq!(v.len(), 1);
    m.0.clear();
    v[0].draw(&mut m, 3.);
    assert!(m.0.len() > muzzle * 10);
    s.shots.clear();
    track_smoke(&mut v, &s, 9.);
    assert!(v.is_empty());
}
