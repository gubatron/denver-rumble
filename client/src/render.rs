use relay_sim::*;
use wasm_bindgen::JsCast;
use web_sys::{
    HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlBuffer, WebGlUniformLocation,
    WebGlVertexArrayObject,
};
type Pt = [f32; 3];
const DARK: u32 = 0x202d38;
const GOLD: u32 = 0xffbc27;
const PAINT: u32 = 0xe1e2cf;
pub const TEAM: [u32; 2] = [0x35caff, 0xff482c];
pub const PICK: [u32; 10] = [
    0x4ebaff, 0x7cff96, 0xffdc35, 0xeb83ff, 0xff8640, 0xffec9d, 0xffd468, 0xff6154, 0xa8edff,
    0xbffa64,
];
pub const S: f32 = 0.755;
pub const C: f32 = 0.656;
pub fn screen(d: V, h: f32) -> V {
    V(d.0 * 0.8 + d.1 * 0.6, (-d.0 * 0.6 + d.1 * 0.8) * S - h * C)
}
pub fn unproject(d: V) -> V {
    V(d.0 * 0.8 - d.1 * 0.6 / S, d.0 * 0.6 + d.1 * 0.8 / S)
}
#[derive(Default)]
struct Mesh(Vec<f32>);
fn pt(v: V, y: f32) -> Pt {
    [v.0, y, v.1]
}
fn plus(a: Pt, b: Pt) -> Pt {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
impl Mesh {
    fn tri(&mut self, a: Pt, b: Pt, c: Pt, k: u32, s: f32) {
        let color = [
            (k >> 16) as f32 * s / 255.,
            ((k >> 8) & 255) as f32 * s / 255.,
            (k & 255) as f32 * s / 255.,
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
        let hi = base.map(|p| plus(a, pt(p, h)));
        let lo = base.map(|p| plus(a, pt(p, -h)));
        self.quad(hi, k, 1.05);
        for i in 0..4 {
            let j = (i + 1) % 4;
            let n = (base[j] + base[i]).unit();
            self.quad(
                [lo[i], lo[j], hi[j], hi[i]],
                k,
                0.69 - 0.19 * n.0 + 0.07 * n.1,
            );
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
            self.line(v(i), v(i + 1), y, w, k)
        }
    }
    fn drum(&mut self, p: V, y: f32, h: f32, r: f32, k: u32, n: usize) {
        for i in 0..n {
            let v = |j| p + V(r, 0.).rot(j as f32 * std::f32::consts::TAU / n as f32);
            let (a, b) = (v(i), v(i + 1));
            self.tri(pt(p, y + h), pt(a, y + h), pt(b, y + h), k, 1.12);
            self.quad(
                [pt(a, y), pt(b, y), pt(b, y + h), pt(a, y + h)],
                k,
                0.66 - 0.24 * (a - p).unit().0,
            )
        }
    }
    fn shadow(&mut self, p: V, w: f32, d: f32, h: f32) {
        let a = V(w / 2., d / 2.);
        let b = V(w / 2., -d / 2.);
        let v = V(0.52, -0.27) * h;
        for (l, r) in [(p + a, p + b), (p + b, p - a)] {
            self.quad([l, r, r + v, l + v].map(|p| pt(p, 0.035)), 0x394855, 1.)
        }
    }
}
mod denver;
fn arena() -> Mesh {
    let mut m = Mesh::default();
    m.bx([0., -1., 0.], [220., 0.2, 220.], 0x237887);
    let mut seed = 31u32;
    let mut rnd = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    for _ in 0..1800 {
        let p = V(rnd() * 110. - 55., rnd() * 84. - 42.);
        m.line(p, p + V(rnd() * 2., 0.), -0.87, 0.07, 0x54a6a7)
    }
    m.bx([0., -0.61, 0.], [68., 1.2, 46.], 0x374651);
    for x in -10..10 {
        for z in -7..7 {
            let p = V((x as f32 + 0.5) * 3.4, (z as f32 + 0.5) * 46. / 14.);
            let col = if p.1.abs() < 3.4 || p.0.abs() < 3.5 {
                0x55616a
            } else {
                0x798584
            };
            m.bx(
                pt(p, -0.011),
                [3.38, 0.022, 3.264],
                col + (rnd() * 10.) as u32 * 0x010101,
            );
            for dx in [-1.55, 1.55] {
                for dz in [-1.48, 1.48] {
                    m.line(p + V(dx, dz), p + V(dx + 0.075, dz), 0.003, 0.075, 0x46535a)
                }
            }
        }
    }
    for _ in 0..2000 {
        let p = V(rnd() * 67. - 33.5, rnd() * 45. - 22.5);
        m.line(
            p,
            p + V(0.04 + rnd() * 0.18, 0.),
            0.004,
            0.02 + rnd() * 0.04,
            0x677576,
        )
    }
    for i in -16..17 {
        let x = i as f32 * 2.;
        m.line(V(x, 0.), V(x + 1., 0.), 0.008, 0.09, PAINT);
    }
    for k in [-1., 1.] {
        for z in [-3.12, 3.12] {
            m.line(V(3.5 * k, z), V(33. * k, z), 0.01, 0.1, GOLD);
        }
        for x in [-3.2, 3.2] {
            m.line(V(x, k * 3.5), V(x, k * 22.), 0.01, 0.09, PAINT);
        }
        for j in -4..5 {
            m.bx(
                [k * 4.4, 0.011, j as f32 * 0.64],
                [1.45, 0.004, 0.29],
                0xbec3b3,
            )
        }
        for i in -11..=11 {
            let x = i as f32 * 2.9;
            m.bx([x, 0.24, k * 22.89], [2.85, 0.48, 0.27], DARK);
            m.bx([x, 0.52, k * 22.89], [2.72, 0.08, 0.29], GOLD);
            m.bx([x, 0.64, k * 22.89], [0.21, 1.28, 0.32], DARK);
            m.bx([x, 1.12, k * 22.89], [2.93, 0.08, 0.09], PAINT);
        }
        for j in -11..=11 {
            m.bx(
                [k * 33.9, 0.4, j as f32 * 2.],
                [0.3, 0.8, 1.96],
                if j % 2 == 0 { GOLD } else { DARK },
            );
        }
        for x in [-22., 18.] {
            let p = V(x, k * 27.);
            m.bx(pt(p, 0.), [5., 2., 4.], DARK);
            for d in [-1., 1.] {
                m.bx(pt(p + V(d, 0.), 4.), [0.45, 7., 0.52], GOLD);
                for n in 0..6 {
                    m.bx(pt(p, n as f32 + 2.), [2.5, 0.18, 0.35], 0xe38517)
                }
            }
            m.bx(pt(p, 8.), [4., 1.8, 2.8], GOLD);
            m.bx(pt(p + V(0., -k * 1.45), 8.2), [3.8, 0.86, 0.14], DARK);
            m.bx(pt(p + V(3., 0.), 9.4), [15., 0.8, 0.8], GOLD);
            for d in [9., 9.6] {
                m.bx(pt(p + V(d, 0.), 7.), [0.06, 4., 0.06], DARK)
            }
            m.bx(pt(p + V(9.3, 0.), 5.), [0.95, 0.55, 0.55], GOLD);
        }
        let team = usize::from(k > 0.);
        for z in [-13., 0., 13.] {
            let p = V(31. * k, z);
            m.ring(p, 0.022, 2.1, 0.13, TEAM[team], 32);
            for j in [-1., 1.] {
                m.line(
                    p + V(-0.6 * k, 0.),
                    p + V(0.5 * k, j * 0.84),
                    0.025,
                    0.24,
                    TEAM[team],
                );
            }
        }
    }
    m.ring(V(0., 0.), 0.017, 2.8, 0.11, GOLD, 48);
    for Cover(p, r, t) in map() {
        let h = if t == 2 { 1.45 } else { 2.22 };
        m.shadow(p, r.0 * 2., r.1 * 2., h);
        // Stenciled safety corners around the freight lanes.
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                let v = p + V(x * (r.0 + 0.29), z * (r.1 + 0.29));
                m.line(v, v - V(x * 0.57, 0.), 0.029, 0.08, 0xf9c969);
                m.line(v, v - V(0., z * 0.57), 0.029, 0.08, 0xf9c969);
            }
        }
        let mut block = |x, y, z, w, d, f, k| {
            let (v, b) = if r.1 > r.0 {
                (V(z, x), [f, d, w])
            } else {
                (V(x, z), [w, d, f])
            };
            m.bx(pt(p + v, y), b, k)
        };
        if t == 2 {
            let a = r.0;
            block(0., h / 2., 0., a * 2., h, a * 2., 0x987449);
            for x in [-a + 0.16, a - 0.16] {
                block(x, h / 2., 0., 0.15, h + 0.06, 2. * a + 0.06, DARK);
                block(0., h / 2., x, a * 2. + 0.06, h + 0.09, 0.15, DARK);
            }
            block(0., h + 0.04, 0., 0.6, 0.04, 0.32, PAINT);
        } else {
            let k = if t == 0 { 0xe65423 } else { 0x287b97 };
            block(0., 1.1, 0., 5.98, 2.2, 2.58, k);
            for j in -8..=8 {
                let x = j as f32 * 0.33;
                block(x, 1.18, 0., 0.13, 2.11, 2.63, k + 0x0c0b08)
            }
            for s in [-1., 1.] {
                for y in [0.14, 2.16] {
                    block(0., y, s * 1.29, 6.06, 0.14, 0.12, DARK);
                }
                for z in [-1.23, 1.23] {
                    block(s * 2.94, 1.14, z, 0.17, 2.29, 0.18, DARK);
                }
                for z in [-0.8, -0.22, 0.22, 0.8] {
                    block(3. * s, 1.12, z, 0.07, 2.07, 0.05, PAINT);
                }
                block(-1.86, 1.56, s * 1.33, 1.24, 0.51, 0.04, PAINT);
                block(1.9, 2.25, s * 0.93, 1.44, 0.03, 0.18, PAINT);
            }
            block(-2.14, 2.26, 0., 1., 0.03, 1.5, DARK);
            for j in -2..=2 {
                block(-2.14, 2.29, j as f32 * 0.25, 0.74, 0.04, 0.09, 0x75898c)
            }
        }
    }
    m
}
fn fighter(m: &mut Mesh, p: &Player, t: f32, me: bool) {
    let c = TEAM[p.team];
    let f = p.dir;
    let r = V(-f.1, f.0);
    let q = p.p;
    m.drum(q + V(0.24, -0.12), 0.041, 0.002, 0.59, 0x303b47, 12);
    m.line(q, q + V(0.92, -0.43), 0.043, 0.77, 0x303b47);
    m.drum(q + V(0.91, -0.43), 0.044, 0.002, 0.39, 0x303b47, 10);
    let first = m.0.len();
    if p.armor > 0 {
        m.oriented(pt(q - f * 0.46, 1.36), [0.24, 0.16, 0.56], 0xa9ced6, f);
    }
    if p.height == 0. && p.dead == 0 && (me || p.safe > 0) {
        m.ring(q, 0.055, 0.91, 0.074, if me { 0xc6ff44 } else { PAINT }, 28)
    }
    let crawl = p.down > 0;
    let bob = if p.moving {
        (t * if p.sprinting { 22. } else { 14. }).sin()
    } else {
        0.
    };
    let mut b = |x, y, z, w, h, d, k| m.oriented(pt(q + f * x + r * z, y), [w, h, d], k, f);
    if crawl {
        b(0., 0.32, 0., 1.45, 0.47, 0.74, c);
        b(0.68, 0.43, 0., 0.6, 0.51, 0.6, DARK);
        for s in [-1., 1.] {
            b(-0.92, 0.2, s * 0.21, 0.72, 0.35, 0.29, DARK);
            b(0.52 + s * bob * 0.25, 0.23, s * 0.55, 0.7, 0.31, 0.25, c);
        }
        b(0., 0.6, 0., 0.47, 0.04, 0.17, 0xffffff);
        b(0., 0.61, 0., 0.17, 0.04, 0.47, 0xffffff);
        for v in m.0[first..].chunks_exact_mut(6) {
            v[1] += p.height;
        }
        return;
    }
    for s in [-1., 1.] {
        b(s * bob * 0.21, 0.36, s * 0.21, 0.35, 0.59, 0.33, 0x2b3746);
        b(
            0.06 + s * bob * 0.26,
            0.15,
            s * 0.21,
            0.48,
            0.27,
            0.34,
            0x162331,
        );
        b(
            0.22 + s * bob * 0.19,
            0.39,
            s * 0.21,
            0.12,
            0.22,
            0.25,
            0x556276,
        );
    }
    let h = 0.98 + bob.abs() * 0.065;
    b(0., h, 0., 0.6, 0.83, 0.78, c);
    b(0.06, h - 0.19, 0., 0.65, 0.44, 0.81, DARK);
    b(-0.39, h, -0.01, 0.28, 0.66, 0.62, 0x374652);
    b(-0.5, h, 0., 0.11, 0.16, 0.56, c);
    for s in [-1., 1.] {
        b(0.1, h + 0.14, 0.47 * s, 0.49, 0.41, 0.28, c);
        b(0.43, h + 0.06, 0.35 * s, 0.51, 0.28, 0.23, DARK)
    }
    b(0.08, h + 0.57, 0., 0.63, 0.56, 0.66, 0x182731);
    b(0.37, h + 0.57, 0., 0.11, 0.18, 0.53, 0xffcf71);
    b(0.03, h + 0.8, 0., 0.7, 0.28, 0.72, c);
    b(0.04, h + 0.97, 0., 0.52, 0.12, 0.57, c);
    b(0., h + 1.04, 0., 0.46, 0.03, 0.12, PAINT);
    let w = [0.8, 0.57, 1.37, 1.11, 1.48, 0.35, 0.51][p.slot as usize];
    let d = if p.slot == 4 { 0.37 } else { 0.19 };
    b(0.54 + w * 0.5, h + 0.2, 0.15, w, d, d, 0x14212b);
    b(
        0.46 + w,
        h + 0.2,
        0.15,
        0.16,
        d + 0.035,
        d + 0.035,
        if p.slot == 4 { GOLD } else { 0x697784 },
    );
    if p.slot == 2 || p.slot == 3 {
        b(0.93, h + 0.34, 0.15, 0.35, 0.14, 0.14, DARK)
    }
    if p.height > 0. {
        for side in [-1., 1.] {
            let tank = q - f * 0.50 + r * (side * 0.26);
            m.drum(tank, 0.63, 0.93, 0.175, 0x414f5d, 8);
            m.drum(tank, 1.35, 0.13, 0.19, GOLD, 8);
            m.drum(tank, 0.57, 0.14, 0.14, 0x9efaff, 8);
            if p.flying {
                let h = 0.72 + 0.19 * (t * 51. + side).sin();
                m.drum(tank, 0.60 - h, h, 0.105, 0x18dfff, 6);
                m.drum(tank, 0.57 - h * 0.58, h * 0.58, 0.12, 0xe5ffff, 6);
            }
        }
    }
    if p.dead > 0 {
        // Rotate the posed model about an axis perpendicular to the impact.
        let age = (RESPAWN - p.dead) as f32 / HZ as f32;
        let u = (age / 0.46).min(1.);
        let (sin, cos) = (u * u * std::f32::consts::FRAC_PI_2).sin_cos();
        let dir = p.fall;
        for vertex in m.0[first..].chunks_exact_mut(6) {
            let horizontal = (V(vertex[0], vertex[2]) - q).dot(dir);
            let shift = horizontal * (cos - 1.) + (vertex[1] - 0.32) * sin;
            vertex[0] += shift * dir.0;
            vertex[2] += shift * dir.1;
            vertex[1] = (vertex[1] * cos + (0.38 - horizontal) * sin).max(0.07);
            for col in &mut vertex[3..] {
                *col *= 1. - u * 0.46;
            }
        }
    }
    if p.height > 0. {
        for v in m.0[first..].chunks_exact_mut(6) {
            v[1] += p.height;
        }
        if p.dead == 0 {
            m.ring(
                q,
                if p.flying { 0.08 } else { p.height + 0.035 },
                0.87,
                0.06,
                c,
                16,
            );
        }
    }
}
// Flat, irregular pools batched separately so their cost doesn't grow per frame.
fn stain(m: &mut Mesh, b: &Stain, size: f32, walls: &[Cover]) {
    let bounds = walls.iter().find(|&&Cover(q, r, k)| {
        b.height == roof_height(k) && (b.p - q).0.abs() <= r.0 && (b.p - q).1.abs() <= r.1
    });
    let clamp = |mut p: V| {
        if let Some(&Cover(q, r, _)) = bounds {
            p.0 = p.0.clamp(q.0 - r.0, q.0 + r.0);
            p.1 = p.1.clamp(q.1 - r.1, q.1 + r.1);
        }
        pt(p, b.height + 0.048)
    };
    let center = b.p + b.dir * if b.height > 0. { 0.32 } else { 0.88 };
    let seed = b.tick as f32 * 1.87 + b.p.0;
    let edge = |j: usize| {
        let u = (j % 14) as f32;
        V(size * (0.68 + 0.12 * (u * 3.81 + seed).sin()), 0.)
            .rot(u * std::f32::consts::TAU / 14. + seed)
    };
    for j in 0..14 {
        m.tri(
            clamp(center),
            clamp(center + edge(j)),
            clamp(center + edge(j + 1)),
            0x841827,
            1.,
        );
    }
    for j in 0..6 {
        let e = edge(j * 2);
        let c = center + e * 1.5;
        m.tri(
            clamp(c + e * 0.28),
            clamp(c + e.rot(2.) * 0.17),
            clamp(c + e.rot(-2.) * 0.17),
            0x711823,
            1.,
        );
    }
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
    g: Gl,
    camera: WebGlUniformLocation,
    base: Batch,
    level: Option<Level>,
    dyns: Batch,
    blood: Batch,
    pools: Mesh,
    count: usize,
    walls: Vec<Cover>,
    m: Mesh,
}
impl Render {
    pub fn new(canvas: &HtmlCanvasElement) -> Self {
        let opts = js_sys::Object::new();
        for key in ["alpha", "antialias"] {
            js_sys::Reflect::set(&opts, &key.into(), &false.into()).unwrap();
        }
        let g = canvas
            .get_context_with_context_options("webgl2", &opts)
            .unwrap()
            .expect("WebGL 2 required")
            .dyn_into::<Gl>()
            .unwrap();
        let prog = g.create_program().unwrap();
        for (kind, src) in [
            (
                Gl::VERTEX_SHADER,
                r#"#version 300 es
 layout(location=0) in vec3 p;
 layout(location=1) in vec3 color;
 uniform vec4 cam;
 out vec3 v; out vec3 pos;
 void main(){
 vec2 q=p.xz-cam.xy;
 float f=dot(q,vec2(-.6,.8));
 gl_Position=vec4(dot(q,vec2(.8,.6))*cam.z,(p.y*.656-f*.755)*cam.w,-(f*.656+p.y*.755)*.009,1.);
 v=color;pos=p;
 }"#,
            ),
            (
                Gl::FRAGMENT_SHADER,
                r#"#version 300 es
 precision highp float;
 in vec3 v; in vec3 pos;
 out vec4 outColor;
 void main(){
 // Smoke billboards store local coordinates and negative opacity in the color attribute.
 if(v.z<0.){
   float r=dot(v.xy,v.xy);
   float fade=1.-smoothstep(.05,1.,r);
   outColor=vec4(mix(vec3(.28,.32,.36),vec3(.76,.79,.81),.52+.4*v.y),-v.z*fade);
   return;
 }
 float a=fract(52.982*fract(dot(gl_FragCoord.xy,vec2(.06711,.00584))));
 vec3 c=v+(a-.5)*.036;
 c=mix(c,vec3(.064,.105,.15),.08);
 c=(c-.4)*1.13+.39;
 outColor=vec4(c,1.);
 }"#,
            ),
        ] {
            let sh = g.create_shader(kind).unwrap();
            g.shader_source(&sh, src);
            g.compile_shader(&sh);
            assert!(
                g.get_shader_parameter(&sh, Gl::COMPILE_STATUS).as_bool() == Some(true),
                "{:?}",
                g.get_shader_info_log(&sh)
            );
            g.attach_shader(&prog, &sh);
        }
        g.link_program(&prog);
        assert!(g.get_program_parameter(&prog, Gl::LINK_STATUS).as_bool() == Some(true));
        g.use_program(Some(&prog));
        g.enable(Gl::DEPTH_TEST);
        g.depth_func(Gl::LEQUAL);
        let base = Batch::new(&g);
        let dyns = Batch::new(&g);
        Self {
            blood: Batch::new(&g),
            pools: Mesh::default(),
            count: 0,
            level: None,
            walls: vec![],
            camera: g.get_uniform_location(&prog, "cam").unwrap(),
            g,
            base,
            dyns,
            m: Mesh::default(),
        }
    }
    pub fn frame(
        &mut self,
        s: &State,
        cam: V,
        span: V,
        t: f32,
        id: u32,
        shells: &[Shell],
        stains: &[Stain],
        trails: &[Trail],
    ) {
        if self.level != Some(s.level) {
            self.level = Some(s.level);
            self.walls = s.level.cover();
            self.count = 0;
            self.pools.0.clear();
            self.base.send(
                &self.g,
                &match s.level {
                    Level::Denver => denver::plaza(&self.walls),
                    Level::Breakwater => arena(),
                },
            );
        }
        let m = &mut self.m;
        m.0.clear();
        let visible = |p: V, pad: f32| {
            let q = screen(p - cam, 0.);
            q.0.abs() < span.0 * 0.5 + pad && q.1.abs() < span.1 * 0.5 + pad
        };
        let settled = stains.partition_point(|b| s.tick.saturating_sub(b.tick) >= 35);
        if self.count != settled {
            if settled < self.count {
                self.count = 0;
                self.pools.0.clear();
            }
            for b in &stains[self.count..settled] {
                stain(&mut self.pools, b, 1., &self.walls);
            }
            self.count = settled;
            if settled > 0 {
                self.blood.send(&self.g, &self.pools);
            }
        }
        for b in &stains[settled..] {
            let progress = (s.tick.saturating_sub(b.tick) as f32 - 8.) / 27.;
            if progress > 0. {
                stain(m, b, progress, &self.walls);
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
            let p = d.p;
            let k = PICK[d.kind];
            let a = V(1., 0.).rot(t * 1.7);
            let h = 0.91 + 0.14 * (t * 3. + p.0).sin();
            let side = V(-a.1, a.0);
            if d.kind == 4 {
                m.ring(p, 0.2, 0.8, 0.1, k, 10);
                m.oriented(pt(p, h), [1.74, 0.23, 0.26], k, a);
                m.oriented(pt(p, h), [0.37, 0.14, 1.66], k, a);
                m.oriented(pt(p - a * 0.68, h + 0.08), [0.23, 0.16, 0.75], k, a);
                for sign in [-1., 1.] {
                    m.oriented(
                        pt(p + side * (sign * 0.53), h - 0.23),
                        [0.52, 0.22, 0.21],
                        DARK,
                        a,
                    );
                }
                continue;
            }
            if d.kind >= 6 {
                m.oriented(pt(p, 0.29), [1.16, 0.53, 0.74], 0x293644, a);
                m.oriented(pt(p, 0.58), [1.2, 0.11, 0.78], k, a);
                match d.kind {
                    6 | 7 => {
                        for n in -1..=1 {
                            let q = p + a * (n as f32 * 0.3);
                            let rifle = d.kind == 6;
                            m.drum(
                                q,
                                0.63,
                                if rifle { 0.54 } else { 0.34 },
                                if rifle { 0.095 } else { 0.13 },
                                if rifle { GOLD } else { 0xe82721 },
                                6,
                            );
                            m.drum(
                                q,
                                if rifle { 1.17 } else { 0.64 },
                                0.11,
                                0.105,
                                if rifle { DARK } else { GOLD },
                                6,
                            );
                        }
                    }
                    8 => {
                        m.oriented(pt(p, 0.83), [1.28, 0.26, 0.25], DARK, a);
                        m.oriented(pt(p + a * 0.53, 0.83), [0.46, 0.41, 0.41], k, a);
                    }
                    _ => {
                        for n in [-0.25, 0.25] {
                            let q = p + a * n;
                            m.drum(q, 0.64, 0.37, 0.2, 0x547935, 8);
                            m.drum(q, 1.01, 0.15, 0.11, DARK, 6);
                        }
                    }
                }
                continue;
            }
            m.drum(p, 0.04, 0.14, 0.7, DARK, 8);
            m.ring(p, 0.2, 0.62, 0.09, k, 8);
            m.oriented(pt(p, h), [0.78, 0.72, 0.78], k, a);
            m.oriented(pt(p, h + 0.38), [0.55, 0.03, 0.15], DARK, a);
            if d.kind == 1 {
                m.oriented(pt(p, h + 0.39), [0.15, 0.03, 0.55], DARK, a);
            }
        }
        for p in &s.players {
            if visible(p.p, 3. + p.height) {
                fighter(m, p, t, id == p.id)
            }
        }
        for b in &s.shots {
            if !visible(b.end, RAID_RADIUS) && (b.kind >= 5 || !visible(b.p, 30.)) {
                continue;
            }

            let k = TEAM[b.team];
            match b.kind {
                2..=3 => {
                    let dir = (b.end - b.p).unit();
                    let start = b.p + dir * (b.end - b.p).len().min(1.45);
                    let normal = V(-dir.1, dir.0) * 0.03;
                    m.quad(
                        [
                            pt(start + normal, 1.13 + b.start_h),
                            pt(b.end + normal, 1.13 + b.end_h),
                            pt(b.end - normal, 1.13 + b.end_h),
                            pt(start - normal, 1.13 + b.start_h),
                        ],
                        0xffee8d,
                        1.,
                    );
                    m.drum(start, 1.07 + b.start_h, 0.28, 0.20, GOLD, 6);
                    for i in 0..4 {
                        let v = V(0.24 * b.time as f32, 0.).rot(i as f32 * 1.75 + b.time as f32);
                        m.line(b.end + v * 0.45, b.end + v, 1.2 + b.end_h, 0.06, GOLD);
                    }
                    m.drum(b.end, 1. + b.end_h, 0.17, 0.12, GOLD, 5);
                }
                4 => {
                    let frac = (b.time as f32 / ((b.end - b.p).len() * 1.4 + 2.)).min(1.);
                    let q = b.end + (b.p - b.end) * frac;
                    let height = 1. + frac * b.start_h + (1. - frac) * b.end_h;
                    m.line(q, q - (b.end - b.p).unit() * 0.85, height, 0.22, GOLD);
                    m.bx(pt(q, height), [0.34, 0.31, 0.34], DARK)
                }
                5 | 6 => {
                    let r = radius(b.kind);
                    m.ring(b.end, b.end_h + 0.09, r, 0.14, 0xff3021, 44);
                    m.ring(b.end, b.end_h + 0.1, r * b.time as f32 / 70., 0.1, k, 32);
                    if b.kind == 5 {
                        let u = b.time as f32 / 42.;
                        m.bx(
                            pt(
                                b.end + (b.p - b.end) * u,
                                0.3 + b.start_h * u + b.end_h * (1. - u) + 14. * u * (1. - u),
                            ),
                            [0.44, 0.44, 0.44],
                            DARK,
                        )
                    } else {
                        for j in -2..=2 {
                            let h = b.time as f32 * 0.55;
                            m.bx(
                                pt(b.end + V(j as f32 * 1.75, 0.), h),
                                [0.26, 2., 0.26],
                                GOLD,
                            );
                        }
                    }
                }
                _ => {
                    let u = 1. - b.time as f32 / 14.;
                    m.ring(b.end, b.end_h + 0.31, b.p.0 * u, 0.4, GOLD, 32);
                    let raid = b.p.0 >= RAID_RADIUS;
                    if raid {
                        m.ring(b.end, 0.42, b.p.0 * u.sqrt(), 0.66, 0xfff4b1, 52);
                    }
                    for i in 0..if raid { 38 } else { 14 } {
                        let p = b.end + V(b.p.0 * u * 0.7, 0.).rot(i as f32 * 2.4);
                        let w = (1. - u) * if raid { 3.6 } else { 1.9 };
                        m.bx(
                            pt(p, b.end_h + u * (i % 5) as f32 + 0.5),
                            [w, w, w],
                            if i % 2 == 0 { GOLD } else { 0xff5423 },
                        );
                    }
                }
            }
        }
        let g = &self.g;
        g.viewport(0, 0, g.drawing_buffer_width(), g.drawing_buffer_height());
        g.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
        g.uniform4f(Some(&self.camera), cam.0, cam.1, 2. / span.0, 2. / span.1);
        self.base.draw(g);
        if self.count > 0 {
            self.blood.draw(g);
        }
        self.dyns.send(g, m);
        self.dyns.draw(g);
        m.0.clear();
        for trail in trails {
            if visible(
                if trail.shot.kind == 7 {
                    trail.shot.end
                } else {
                    trail.shot.p
                },
                if trail.shot.kind <= 3 { 5. } else { 34. },
            ) {
                trail.draw(m, t);
            }
        }
        if !m.0.is_empty() {
            g.enable(Gl::BLEND);
            g.blend_func(Gl::SRC_ALPHA, Gl::ONE_MINUS_SRC_ALPHA);
            g.depth_mask(false);
            self.dyns.send(g, m);
            self.dyns.draw(g);
            g.depth_mask(true);
            g.disable(Gl::BLEND);
        }
    }
}

pub struct Shell {
    p: V,
    velocity: V,
    h: f32,
    up: f32,
    born: f32,
    shotgun: bool,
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
        let (len, w, color) = if self.shotgun {
            (0.32, 0.145, 0xff3423)
        } else {
            (0.23, 0.09, 0xffc446)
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
            if self.shotgun { GOLD } else { 0xffeb9d },
        );
    }
}
pub fn eject(shells: &mut Vec<Shell>, s: &State, prev: u32, time: f32, me: u32) -> bool {
    let mut kick = false;
    let mut last = None;
    for b in &s.shots {
        if !matches!(b.kind, 2 | 3) {
            continue;
        }
        let tick = s.tick.saturating_sub(3 - b.time);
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
        let mut shell = Shell {
            p: b.p + f * 0.83 + side * 0.26,
            velocity: side * (2.7 + jitter * 0.6) - f * (1.6 - jitter),
            h: b.start_h + 1.34,
            up: 3.2 + jitter,
            born,
            shotgun,
            expires: 0.,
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
fn lifetime(kind: u8) -> f32 {
    match kind {
        2 => 0.42,
        3 => 0.76,
        7 => 7.,
        _ => 5.,
    }
}
pub fn track_smoke(trails: &mut Vec<Trail>, s: &State, now: f32) {
    trails.retain(|b| now - b.impact < lifetime(b.shot.kind));
    for b in &s.shots {
        let dt = match b.kind {
            2 | 3 => b.time as i32 - 3,
            4 | 5 => b.time as i32,
            7 if b.p.0 >= RAID_RADIUS => b.time as i32 - 14,
            _ => continue,
        };
        let tick = s.tick.saturating_add_signed(dt);
        if !trails
            .iter()
            .rev()
            .any(|x| x.shot.owner == b.owner && x.impact_tick == tick && b.kind == x.shot.kind)
        {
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
        let duration = lifetime(b.kind);
        if age >= duration {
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
                puff(m, q, h, size, 0.72 * (1. - age / duration).powf(1.4));
            }
            return;
        }
        if b.kind == 2 || b.kind == 3 || b.kind == 4 {
            let (barrel, width, seconds) = match b.kind {
                2 => (1.9, 0.23, 0.42),
                3 => (1.65, 0.42, 0.76),
                _ => (2.02, 0.55, 0.91),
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
            (dist * 2.).ceil() as u32 + 2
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
            let drift = V(0.16 + 0.05 * seed.sin(), 0.09 * seed.cos()) * life;
            let center = b.end + (b.p - b.end) * u + drift;
            let h = b.start_h * u
                + b.end_h * (1. - u)
                + if rocket { 1. } else { 0.3 + 14. * u * (1. - u) };
            let y = h + life * (0.29 + 0.08 * seed.sin());
            let r = (if rocket { 0.32 } else { 0.23 } + life * 0.22) * (1. + 0.15 * seed.cos());
            let alpha =
                (1. - age.max(0.) / 5.) * (if rocket { 0.53 } else { 0.39 }) / (1. + life * 0.53);
            puff(m, center, y, r, alpha);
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
