#[path = "heat.rs"]
mod heat;
use super::*;
use crate::now;
use clay::Atelier;
use models::Instance;
use std::collections::HashMap;
use web_sys::{WebGlFramebuffer, WebGlProgram, WebGlRenderbuffer, WebGlSampler, WebGlTexture};

// One frame: sun shadows, the scene upside down for wet ground and water, the lit scene
// into a multisampled HDR target, ambient occlusion, mist and shafts of light, particles,
// lens blur, bloom, then motion blur and a filmic grade to the canvas.
/// Width of the painted sky and its levels, from polished to rough, then matt. See sky.frag.
const SKY: i32 = 512;
const SKY_LEVELS: i32 = 6;
/// Levels of the mirrored picture. Damp ground reads the blurry ones.
const MIRROR_LEVELS: i32 = 4;
/// Units where these stay bound: distances to the sun, the sky, the mirrored picture.
const RAW: u32 = 3;
const AROUND: u32 = 4;
const REFLECTED: u32 = 5;
const LAMPLIGHT: u32 = 10;
const BOUNCED: u32 = 11;
const SHADOW: i32 = 2048;
const BLOOM: usize = 5;
/// Bytes per baked model vertex and floats per instance.
const VERTEX: i32 = 20;
const INSTANCE: usize = 28;

macro_rules! shader {
    ($name:literal) => {
        include_str!(concat!("shaders/", $name))
    };
}
#[path = "weather.rs"]
mod weather;
struct Program(WebGlProgram, HashMap<String, WebGlUniformLocation>);
impl Program {
    fn new(g: &Gl, head: &str, vertex: &[&str], fragment: &[&str]) -> Self {
        let prog = g.create_program().unwrap();
        for (kind, parts) in [(Gl::VERTEX_SHADER, vertex), (Gl::FRAGMENT_SHADER, fragment)] {
            let sh = g.create_shader(kind).unwrap();
            let src = format!(
                "#version 300 es\nprecision highp float;precision highp int;precision highp sampler2D;precision highp sampler2DArray;precision highp sampler3D;\n{head}{}",
                parts.concat()
            );
            g.shader_source(&sh, &src);
            g.compile_shader(&sh);
            assert!(
                g.get_shader_parameter(&sh, Gl::COMPILE_STATUS).as_bool() == Some(true),
                "{:?}",
                g.get_shader_info_log(&sh)
            );
            g.attach_shader(&prog, &sh);
        }
        g.link_program(&prog);
        assert!(
            g.get_program_parameter(&prog, Gl::LINK_STATUS).as_bool() == Some(true),
            "{:?}",
            g.get_program_info_log(&prog)
        );
        let n = g
            .get_program_parameter(&prog, Gl::ACTIVE_UNIFORMS)
            .as_f64()
            .unwrap() as u32;
        let uniforms = (0..n)
            .filter_map(|i| {
                let name = g.get_active_uniform(&prog, i)?.name();
                let at = g.get_uniform_location(&prog, &name)?;
                Some((name.trim_end_matches("[0]").to_owned(), at))
            })
            .collect();
        Self(prog, uniforms)
    }
    /// Uniforms the compiler removed resolve to None, which WebGL ignores.
    fn at(&self, name: &str) -> Option<&WebGlUniformLocation> {
        self.1.get(name)
    }
}
struct Target {
    frame: WebGlFramebuffer,
    image: WebGlTexture,
    w: i32,
    h: i32,
}
impl Target {
    fn new(g: &Gl, format: u32, w: i32, h: i32) -> Self {
        let (w, h) = (w.max(1), h.max(1));
        let image = texture(g, format, w, h, Gl::LINEAR);
        let frame = g.create_framebuffer().unwrap();
        g.bind_framebuffer(Gl::FRAMEBUFFER, Some(&frame));
        attach(g, Gl::COLOR_ATTACHMENT0, &image);
        Self { frame, image, w, h }
    }
    fn bind(&self, g: &Gl) {
        g.bind_framebuffer(Gl::FRAMEBUFFER, Some(&self.frame));
        g.viewport(0, 0, self.w, self.h);
    }
    fn free(&self, g: &Gl) {
        g.delete_framebuffer(Some(&self.frame));
        g.delete_texture(Some(&self.image));
    }
}
fn texture(g: &Gl, format: u32, w: i32, h: i32, filter: u32) -> WebGlTexture {
    leveled(g, format, w, h, filter, 1)
}
fn leveled(g: &Gl, format: u32, w: i32, h: i32, filter: u32, levels: i32) -> WebGlTexture {
    let t = g.create_texture().unwrap();
    g.bind_texture(Gl::TEXTURE_2D, Some(&t));
    g.tex_storage_2d(Gl::TEXTURE_2D, levels, format, w, h);
    let small = if levels > 1 {
        Gl::LINEAR_MIPMAP_LINEAR
    } else {
        filter
    };
    for (k, v) in [
        (Gl::TEXTURE_MIN_FILTER, small),
        (Gl::TEXTURE_MAG_FILTER, filter),
        (Gl::TEXTURE_WRAP_S, Gl::CLAMP_TO_EDGE),
        (Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE),
    ] {
        g.tex_parameteri(Gl::TEXTURE_2D, k, v as i32);
    }
    t
}
fn attach(g: &Gl, slot: u32, image: &WebGlTexture) {
    g.framebuffer_texture_2d(Gl::FRAMEBUFFER, slot, Gl::TEXTURE_2D, Some(image), 0);
}
/// Side of a material in texels, and how many there are. See matter.frag.
const MATTER: i32 = 512;
const MATTERS: i32 = 10;
/// Where their textures stay bound.
const TONES: u32 = 6;
/// Paints every material into two stacks of textures: color with roughness, and relief.
fn matter(g: &Gl) {
    let p = Program::new(g, "", &[shader!("screen.vert")], &[shader!("matter.frag")]);
    let sharp = g
        .get_extension("EXT_texture_filter_anisotropic")
        .ok()
        .flatten();
    let stacks = [0, 1].map(|i| {
        g.active_texture(Gl::TEXTURE0 + TONES + i);
        let t = g.create_texture().unwrap();
        g.bind_texture(Gl::TEXTURE_2D_ARRAY, Some(&t));
        let levels = MATTER.ilog2() as i32 + 1;
        g.tex_storage_3d(
            Gl::TEXTURE_2D_ARRAY,
            levels,
            Gl::RGBA8,
            MATTER,
            MATTER,
            MATTERS,
        );
        let linear = Gl::LINEAR_MIPMAP_LINEAR as i32;
        g.tex_parameteri(Gl::TEXTURE_2D_ARRAY, Gl::TEXTURE_MIN_FILTER, linear);
        if sharp.is_some() {
            // TEXTURE_MAX_ANISOTROPY_EXT: the ground is always seen at an angle.
            g.tex_parameteri(Gl::TEXTURE_2D_ARRAY, 0x84fe, 4);
        }
        t
    });
    let frame = g.create_framebuffer().unwrap();
    g.bind_framebuffer(Gl::FRAMEBUFFER, Some(&frame));
    let both = js_sys::Array::of2(&Gl::COLOR_ATTACHMENT0.into(), &Gl::COLOR_ATTACHMENT1.into());
    g.draw_buffers(&both);
    g.viewport(0, 0, MATTER, MATTER);
    g.use_program(Some(&p.0));
    let blank = g.create_vertex_array().unwrap();
    g.bind_vertex_array(Some(&blank));
    for layer in 0..MATTERS {
        for (slot, t) in (Gl::COLOR_ATTACHMENT0..).zip(&stacks) {
            g.framebuffer_texture_layer(Gl::FRAMEBUFFER, slot, Some(t), 0, layer);
        }
        g.uniform1i(p.at("layer"), layer);
        g.draw_arrays(Gl::TRIANGLES, 0, 3);
    }
    for i in 0..2 {
        g.active_texture(Gl::TEXTURE0 + TONES + i);
        g.generate_mipmap(Gl::TEXTURE_2D_ARRAY);
    }
    g.active_texture(Gl::TEXTURE0);
    g.delete_framebuffer(Some(&frame));
    g.delete_program(Some(&p.0));
}
/// Everything that depends on the canvas size.
struct Screen {
    size: (i32, i32),
    full: bool,
    multi: WebGlFramebuffer,
    buffers: [WebGlRenderbuffer; 2],
    /// Resolved color, shared by a framebuffer with depth and one without.
    scene: Target,
    resolve: WebGlFramebuffer,
    depth: WebGlTexture,
    occlusion: Target,
    fog: Target,
    /// The scene upside down, for puddles and lakes, and its depth.
    mirror: Target,
    mirror_depth: WebGlRenderbuffer,
    /// How far fighters move while the shutter is open.
    moves: Target,
    /// Fighters in flat color, to draw outlines from.
    mask: Target,
    soft: Target,
    bloom: Vec<Target>,
}
impl Screen {
    fn new(g: &Gl, hdr: u32, w: i32, h: i32, full: bool) -> Self {
        let samples = if !full {
            0
        } else {
            g.get_parameter(Gl::MAX_SAMPLES)
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(0.)
                .min(4.) as i32
        };
        let multi = g.create_framebuffer().unwrap();
        g.bind_framebuffer(Gl::FRAMEBUFFER, Some(&multi));
        let buffers = [
            (hdr, Gl::COLOR_ATTACHMENT0),
            (Gl::DEPTH_COMPONENT24, Gl::DEPTH_ATTACHMENT),
        ]
        .map(|(format, slot)| {
            let b = g.create_renderbuffer().unwrap();
            g.bind_renderbuffer(Gl::RENDERBUFFER, Some(&b));
            g.renderbuffer_storage_multisample(Gl::RENDERBUFFER, samples, format, w, h);
            g.framebuffer_renderbuffer(Gl::FRAMEBUFFER, slot, Gl::RENDERBUFFER, Some(&b));
            b
        });
        let scene = Target::new(g, hdr, w, h);
        let depth = texture(g, Gl::DEPTH_COMPONENT24, w, h, Gl::NEAREST);
        let resolve = g.create_framebuffer().unwrap();
        g.bind_framebuffer(Gl::FRAMEBUFFER, Some(&resolve));
        attach(g, Gl::COLOR_ATTACHMENT0, &scene.image);
        attach(g, Gl::DEPTH_ATTACHMENT, &depth);
        let mask = Target::new(g, Gl::RGBA8, w, h);
        attach(g, Gl::DEPTH_ATTACHMENT, &depth);
        let (mw, mh) = ((w / 3).max(16), (h / 3).max(16));
        let image = leveled(g, hdr, mw, mh, Gl::LINEAR, MIRROR_LEVELS);
        let frame = g.create_framebuffer().unwrap();
        g.bind_framebuffer(Gl::FRAMEBUFFER, Some(&frame));
        attach(g, Gl::COLOR_ATTACHMENT0, &image);
        let mirror_depth = g.create_renderbuffer().unwrap();
        g.bind_renderbuffer(Gl::RENDERBUFFER, Some(&mirror_depth));
        g.renderbuffer_storage(Gl::RENDERBUFFER, Gl::DEPTH_COMPONENT24, mw, mh);
        g.framebuffer_renderbuffer(
            Gl::FRAMEBUFFER,
            Gl::DEPTH_ATTACHMENT,
            Gl::RENDERBUFFER,
            Some(&mirror_depth),
        );
        let mirror = Target {
            frame,
            image,
            w: mw,
            h: mh,
        };
        Self {
            size: (w, h),
            full,
            multi,
            buffers,
            scene,
            resolve,
            depth,
            occlusion: Target::new(g, Gl::RGBA8, w / 2, h / 2),
            fog: Target::new(g, hdr, w / 4, h / 4),
            mirror,
            mirror_depth,
            moves: Target::new(g, hdr, w / 8, h / 8),
            mask,
            soft: Target::new(g, hdr, w / 2, h / 2),
            bloom: (1..=BLOOM)
                .map(|i| Target::new(g, hdr, w >> i, h >> i))
                .collect(),
        }
    }
    fn free(&self, g: &Gl) {
        for t in [
            &self.scene,
            &self.occlusion,
            &self.fog,
            &self.mirror,
            &self.moves,
            &self.mask,
            &self.soft,
        ]
        .into_iter()
        .chain(&self.bloom)
        {
            t.free(g);
        }
        g.delete_framebuffer(Some(&self.multi));
        g.delete_framebuffer(Some(&self.resolve));
        g.delete_texture(Some(&self.depth));
        for b in self.buffers.iter().chain([&self.mirror_depth]) {
            g.delete_renderbuffer(Some(b));
        }
    }
}
/// Baked models drawn many times. One buffer holds the instances of all of them.
struct Crowd {
    vao: WebGlVertexArrayObject,
    models: WebGlBuffer,
    buffer: WebGlBuffer,
    /// Model, sculpted part, first instance and how many.
    spans: Vec<(Model, u16, i32, i32)>,
    /// What to draw in which order: sculpted part, model and place in the list.
    order: Vec<u64>,
}
impl Crowd {
    fn new(g: &Gl, models: &WebGlBuffer) -> Self {
        let vao = g.create_vertex_array().unwrap();
        g.bind_vertex_array(Some(&vao));
        vertices(g, models);
        for i in 3..10 {
            g.enable_vertex_attrib_array(i);
            g.vertex_attrib_divisor(i, 1);
        }
        Self {
            vao,
            models: models.clone(),
            buffer: g.create_buffer().unwrap(),
            spans: vec![],
            order: vec![],
        }
    }
    fn send(&mut self, g: &Gl, instances: &[Instance], scratch: &mut Vec<f32>) {
        // Sort small keys, not the instances: those are ten times as big.
        self.spans.clear();
        scratch.clear();
        self.add(instances, scratch);
        self.upload(g, scratch);
    }
    /// Appends to what will be drawn, and says which spans that made.
    fn add(&mut self, instances: &[Instance], scratch: &mut Vec<f32>) -> std::ops::Range<usize> {
        let from = self.spans.len();
        let before = scratch.len() / INSTANCE;
        self.order.clear();
        self.order.extend(
            (0u64..)
                .zip(instances)
                .map(|(n, i)| u64::from(i.clay) << 48 | (i.model as u64) << 32 | n),
        );
        self.order.sort_unstable();
        for (n, key) in self.order.iter().enumerate() {
            let i = &instances[*key as u32 as usize];
            scratch.extend_from_slice(&i.data);
            match self.spans[from..].last_mut() {
                Some(s) if s.0 == i.model && s.1 == i.clay => s.3 += 1,
                _ => self.spans.push((i.model, i.clay, (before + n) as i32, 1)),
            }
        }
        from..self.spans.len()
    }
    fn upload(&self, g: &Gl, scratch: &[f32]) {
        g.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.buffer));
        // Buffer data is copied synchronously before any further Wasm allocations.
        unsafe {
            let view = js_sys::Float32Array::view(scratch);
            g.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &view, Gl::DYNAMIC_DRAW);
        }
    }
    fn draw(&self, g: &Gl, cast: &Cast) {
        self.some(g, cast, 0..self.spans.len());
    }
    fn some(&self, g: &Gl, cast: &Cast, spans: std::ops::Range<usize>) {
        if spans.is_empty() {
            return;
        }
        g.bind_vertex_array(Some(&self.vao));
        // Baked models come first, all from one buffer. Every sculpt has its own.
        vertices(g, &self.models);
        let stride = INSTANCE as i32 * 4;
        for &(model, clay, first, count) in &self.spans[spans] {
            let (at, n) = match clay {
                0 => models::range(model),
                clay => {
                    let Some((buffer, n)) = &cast.parts[clay as usize - 1] else {
                        continue;
                    };
                    vertices(g, buffer);
                    (0, *n)
                }
            };
            g.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.buffer));
            for i in 0..7 {
                g.vertex_attrib_pointer_with_i32(
                    i as u32 + 3,
                    4,
                    Gl::FLOAT,
                    false,
                    stride,
                    first * stride + i * 16,
                );
            }
            g.draw_arrays_instanced(Gl::TRIANGLES, at, n, count);
        }
    }
}
/// The sculpted parts. Work on them is spread over many frames, a few milliseconds
/// in each, because a head takes longer than a frame lasts.
struct Cast {
    atelier: Atelier,
    parts: Vec<Option<(WebGlBuffer, i32)>>,
    /// What is on the workbench, and its number.
    work: Option<(usize, clay::Work)>,
    /// The close-up part that somebody is waiting for.
    wanted: Option<usize>,
}
/// Parts for the arena come first, then those for close-ups.
const FINE: usize = heroes::CLAYS / 2;
impl Cast {
    fn new() -> Self {
        Self {
            atelier: Atelier::new(heroes::CLAY),
            parts: vec![None; heroes::CLAYS],
            work: None,
            wanted: None,
        }
    }
    fn begin(&mut self, n: usize) {
        if self.work.as_ref().is_none_or(|w| w.0 != n) {
            let (hero, part, detail) = heroes::unclay(n);
            self.work = Some((n, self.atelier.begin(hero, part, detail)));
        }
    }
    /// One slice of the part on the workbench. False when there is none.
    fn step(&mut self, g: &Gl) -> bool {
        let Some((n, work)) = &mut self.work else {
            return false;
        };
        if let Some(mesh) = work.step() {
            let buffer = g.create_buffer().unwrap();
            g.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
            g.buffer_data_with_u8_array(Gl::ARRAY_BUFFER, &mesh, Gl::STATIC_DRAW);
            self.parts[*n] = Some((buffer, mesh.len() as i32 / VERTEX));
            self.work = None;
        }
        true
    }
    /// Works for this many seconds on what is needed next.
    fn rehearse(&mut self, g: &Gl, seconds: f32) {
        let end = now() + seconds;
        while now() < end {
            if self.work.is_none() {
                // Everything for the arena first. The finer ones wait until somebody looks.
                let next = (0..FINE).find(|&n| self.parts[n].is_none());
                // The sculptor looks at one champion, and only close up.
                let next = next.filter(|_| cfg!(not(feature = "atelier")));
                let Some(n) = next.or(self.wanted.take()) else {
                    if arenas::airport::rehearse() || stages::airport::rehearse() {
                        continue;
                    }
                    return;
                };
                self.begin(n);
            }
            self.step(g);
        }
    }
    /// Makes sure that these figures can be drawn. A part for the arena that is still
    /// missing has to be finished now. For a close-up one, the other stands in.
    fn ready(&mut self, g: &Gl, instances: &mut [Instance]) {
        self.wanted = None;
        let mut wearer = None;
        for i in instances.iter_mut().filter(|i| i.clay > 0) {
            let mut n = i.clay as usize - 1;
            // Some weapons are shared, but a head has one owner.
            if n >= FINE && heroes::unclay(n).1 == 0 {
                wearer = Some(heroes::unclay(n).0);
            }
            if n >= FINE && self.parts[n].is_none() {
                // The face comes first, everybody looks at that.
                let late = |n: usize| (1..8).contains(&heroes::unclay(n).1);
                if self.wanted.is_none_or(|w| late(w) && !late(n)) {
                    self.wanted = Some(n);
                }
                n -= FINE;
                i.clay = n as u16 + 1;
            }
            if self.parts[n].is_none() {
                self.begin(n);
                while self.parts[n].is_none() {
                    self.step(g);
                }
            }
        }
        // Only the champion on show needs that much memory.
        if let Some(hero) = wearer {
            for n in FINE..heroes::CLAYS {
                if !matches!(heroes::unclay(n), (0, 11.., _)) && heroes::unclay(n).0 != hero {
                    self.drop(g, n);
                }
            }
        }
    }
    fn drop(&mut self, g: &Gl, n: usize) {
        if let Some((buffer, _)) = self.parts[n].take() {
            g.delete_buffer(Some(&buffer));
        }
    }
}
/// Points the current vertex array at a buffer of model vertices.
fn vertices(g: &Gl, buffer: &WebGlBuffer) {
    g.bind_buffer(Gl::ARRAY_BUFFER, Some(buffer));
    for (i, n, kind, norm, at) in [
        (0, 3, Gl::FLOAT, false, 0),
        (1, 3, Gl::BYTE, true, 12),
        (2, 4, Gl::UNSIGNED_BYTE, true, 16),
    ] {
        g.enable_vertex_attrib_array(i);
        g.vertex_attrib_pointer_with_i32(i, n, kind, norm, VERTEX, at);
    }
}
/// What changes from one frame to the next.
pub(super) struct View<'a> {
    pub cam: V,
    pub span: V,
    pub time: f32,
    pub tick: f32,
    pub zone: V,
    pub cutaway: bool,
    pub env: &'a Env,
    pub lights: &'a [Light],
    /// Height above the ground that the lens focuses on.
    pub focus: f32,
    /// Everything this close to that plane is sharp, however far the camera is zoomed in.
    pub deep: f32,
    /// Waves on open water: x, z, radius and strength. At most 24.
    pub rings: &'a [[f32; 4]],
    /// Whether anything here can mirror the scene.
    pub mirror: bool,
    /// How far the camera moves while the shutter is open, or none without motion blur.
    pub pan: Option<V>,
    /// Squares over moving fighters, colored with the way they go meanwhile.
    pub moves: &'a Mesh,
    /// A single figure up close: sharp everywhere, with finer shadows.
    pub studio: bool,
}
/// Pictures of distances around lights. See lamps.rs.
struct LampMaps {
    /// Only what stands still, then the same with everybody in it.
    still: (WebGlFramebuffer, WebGlTexture),
    live: (WebGlFramebuffer, WebGlTexture),
    lamps: lamps::Lamps,
    /// The scenery's buffer again, in the order of the cells.
    vao: WebGlVertexArrayObject,
    order: WebGlBuffer,
    cells: lamps::Cells,
    /// Standing models, where they are and how far they reach.
    props: Vec<(Instance, Pt, f32)>,
    /// What is drawn for one light after the other.
    crowd: Crowd,
    loose: Batch,
    /// How far each baked model reaches from its origin.
    reach: HashMap<usize, f32>,
}
impl LampMaps {
    fn new(g: &Gl, models: &WebGlBuffer, base: &Batch) -> Self {
        let map = || {
            let (w, h) = (
                lamps::TILE * lamps::FACES as i32,
                lamps::TILE * lamps::SLOTS as i32,
            );
            let image = texture(g, Gl::DEPTH_COMPONENT24, w, h, Gl::LINEAR);
            g.tex_parameteri(
                Gl::TEXTURE_2D,
                Gl::TEXTURE_COMPARE_MODE,
                Gl::COMPARE_REF_TO_TEXTURE as i32,
            );
            let frame = g.create_framebuffer().unwrap();
            g.bind_framebuffer(Gl::FRAMEBUFFER, Some(&frame));
            attach(g, Gl::DEPTH_ATTACHMENT, &image);
            (frame, image)
        };
        let vao = g.create_vertex_array().unwrap();
        g.bind_vertex_array(Some(&vao));
        g.bind_buffer(Gl::ARRAY_BUFFER, Some(&base.1));
        for i in 0..2 {
            g.enable_vertex_attrib_array(i);
            g.vertex_attrib_pointer_with_i32(i, 3, Gl::FLOAT, false, 24, i as i32 * 12);
        }
        let order = g.create_buffer().unwrap();
        g.bind_buffer(Gl::ELEMENT_ARRAY_BUFFER, Some(&order));
        g.bind_vertex_array(None);
        Self {
            still: map(),
            live: map(),
            lamps: lamps::Lamps::default(),
            vao,
            order,
            cells: lamps::Cells::default(),
            props: vec![],
            crowd: Crowd::new(g, models),
            loose: Batch::new(g),
            reach: HashMap::new(),
        }
    }
    /// Where a model stands and how far it reaches.
    fn ball(&mut self, i: &Instance) -> (Pt, f32) {
        let d = &i.data;
        let long = (0..3)
            .map(|c| (0..3).map(|r| d[r * 4 + c].powi(2)).sum::<f32>())
            .fold(0., f32::max)
            .sqrt();
        let r = if i.clay > 0 {
            1.4
        } else {
            *self.reach.entry(i.model as usize).or_insert_with(|| {
                let (at, n) = models::range(i.model);
                models::DATA[at as usize * VERTEX as usize..][..n as usize * VERTEX as usize]
                    .chunks_exact(VERTEX as usize)
                    .map(|v| {
                        let at = |k: usize| f32::from_le_bytes(v[k..k + 4].try_into().unwrap());
                        at(0).powi(2) + at(4).powi(2) + at(8).powi(2)
                    })
                    .fold(0., f32::max)
                    .sqrt()
            })
        };
        ([d[3], d[7], d[11]], r * long)
    }
    fn load(&mut self, g: &Gl, scene: &Mesh) {
        let (cells, order) = lamps::Cells::new(&scene.0);
        self.cells = cells;
        g.bind_vertex_array(Some(&self.vao));
        g.bind_buffer(Gl::ELEMENT_ARRAY_BUFFER, Some(&self.order));
        // Buffer data is copied synchronously before any further Wasm allocations.
        unsafe {
            let view = js_sys::Uint32Array::view(&order);
            g.buffer_data_with_array_buffer_view(Gl::ELEMENT_ARRAY_BUFFER, &view, Gl::STATIC_DRAW);
        }
        g.bind_vertex_array(None);
        self.load_props(scene);
    }
    fn load_props(&mut self, scene: &Mesh) {
        self.props = scene
            .1
            .iter()
            .map(|i| {
                let (at, r) = self.ball(i);
                (*i, at, r)
            })
            .collect();
        self.lamps.reset();
    }
}
/// The part of a map that belongs to one light, or to one of its sides.
fn tile(slot: usize, face: Option<usize>) -> [i32; 4] {
    let t = lamps::TILE;
    match face {
        Some(f) => [f as i32 * t, slot as i32 * t, t, t],
        None => [0, slot as i32 * t, t * lamps::FACES as i32, t],
    }
}
/// Textures of what `bounce` found out, and where they lie.
struct Bounced {
    images: [WebGlTexture; 2],
    from: Pt,
    span: Pt,
    since: f32,
}
struct Decals {
    program: Program,
    vao: WebGlVertexArrayObject,
    buffer: WebGlBuffer,
}
impl Decals {
    fn new(g: &Gl) -> Self {
        let common = shader!("common.glsl");
        let program = Program::new(
            g,
            "",
            &[common, shader!("scar.vert")],
            &[common, shader!("scar.frag")],
        );
        let vao = g.create_vertex_array().unwrap();
        let buffer = g.create_buffer().unwrap();
        g.bind_vertex_array(Some(&vao));
        // WebGL requires an active attribute with divisor zero for instanced draws.
        let corners = g.create_buffer().unwrap();
        g.bind_buffer(Gl::ARRAY_BUFFER, Some(&corners));
        g.buffer_data_with_u8_array(Gl::ARRAY_BUFFER, &[0, 0, 1, 0, 0, 1, 1, 1], Gl::STATIC_DRAW);
        g.enable_vertex_attrib_array(2);
        g.vertex_attrib_pointer_with_i32(2, 2, Gl::UNSIGNED_BYTE, false, 2, 0);
        g.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
        g.buffer_data_with_i32(Gl::ARRAY_BUFFER, scars::LIMIT as i32 * 32, Gl::DYNAMIC_DRAW);
        for i in 0..2 {
            g.enable_vertex_attrib_array(i);
            g.vertex_attrib_pointer_with_i32(i, 4, Gl::FLOAT, false, 32, i as i32 * 16);
            g.vertex_attrib_divisor(i, 1);
        }
        g.bind_vertex_array(None);
        Self {
            program,
            vao,
            buffer,
        }
    }
    fn draw(&self, g: &Gl, v: &View, instances: &[[f32; 8]]) {
        let p = &self.program;
        g.uniform4f(p.at("cam"), v.cam.0, v.cam.1, 2. / v.span.0, 2. / v.span.1);
        g.uniform3fv_with_f32_array(p.at("sunDir"), &v.env.sun);
        g.uniform3fv_with_f32_array(p.at("sunColor"), &v.env.sun_color);
        g.uniform3fv_with_f32_array(p.at("skyColor"), &v.env.sky);
        g.bind_vertex_array(Some(&self.vao));
        g.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.buffer));
        // Synchronous upload without allocating while the Wasm view is live.
        unsafe {
            let data = js_sys::Float32Array::view(instances.as_flattened());
            g.buffer_sub_data_with_i32_and_array_buffer_view(Gl::ARRAY_BUFFER, 0, &data);
        }
        g.draw_arrays_instanced(Gl::TRIANGLE_STRIP, 0, 4, instances.len() as i32);
    }
}
pub(super) struct Gpu {
    decals: Decals,
    bounced: Option<Bounced>,
    around: LampMaps,
    /// Slot and strength of each light's shadows in this frame.
    lamped: Vec<[f32; 2]>,
    cast: Cast,
    g: Gl,
    hdr: u32,
    scene: [Program; 2],
    mirrors: [Program; 2],
    casters: [Program; 2],
    masks: [Program; 2],
    outline: Program,
    weather: weather::Weather,
    puff: Program,
    heat: Program,
    hot: Batch,
    plumes: Mesh,
    occlusion: Program,
    shade: Program,
    fog: Program,
    veil: Program,
    sky: Program,
    filter: Program,
    moving: Program,
    focus: Program,
    down: Program,
    up: Program,
    grade: Program,
    empty: WebGlVertexArrayObject,
    sun: WebGlFramebuffer,
    sun_map: WebGlTexture,
    /// Reads distances from the sun's map, which otherwise only answers yes or no.
    raw: WebGlSampler,
    /// The sky as painted and as surfaces see it, and the hour it was painted for.
    heavens: [WebGlTexture; 2],
    painted: Option<[Pt; 4]>,
    moved: Batch,
    base: Batch,
    props: Crowd,
    dyns: Batch,
    crowd: Crowd,
    puffs: Batch,
    traced: (Batch, Crowd),
    pub blood: Batch,
    screen: Option<Screen>,
    /// False drops anti-aliasing, occlusion and the lens on slow machines.
    pub full: bool,
    /// Mirrored scenes and shadows that soften with distance.
    pub rich: bool,
    scratch: Vec<f32>,
}
impl Gpu {
    pub fn new(g: Gl) -> Self {
        // Without float targets the picture still works, with clipped highlights.
        let float = g.get_extension("EXT_color_buffer_float").ok().flatten();
        let half = g
            .get_extension("EXT_color_buffer_half_float")
            .ok()
            .flatten();
        let hdr = if float.or(half).is_some() {
            Gl::RGBA16F
        } else {
            Gl::RGBA8
        };
        let common = shader!("common.glsl");
        let lamps_head = format!(
            "#define LAMPS\n#define LAMP_SLOTS {}.\n#define LAMP_FACES {}.\n#define LAMP_NEAR {:?}\n#define LAMP_FAR {:?}\n#define LAMP_MARGIN {:?}\n#define LAMP_TAPS 6\n",
            lamps::SLOTS,
            lamps::FACES,
            lamps::PLANES.0,
            lamps::PLANES.1,
            lamps::MARGIN,
        );
        let scene = |vertex, head: &str| {
            Program::new(
                &g,
                &format!(
                    "precision highp sampler2DShadow;\n{head}#define SEEK 6\n#define TAPS 9\n#define GLOW_LEVEL 1.7\n#define GLOW_WINDOWS 1.1\n"
                ),
                &[common, vertex],
                &[common, shader!("scene.frag")],
            )
        };
        let casters = |vertex| {
            Program::new(
                &g,
                "#define SUN\n",
                &[common, vertex],
                &[shader!("shadow.frag")],
            )
        };
        let masks = |vertex| {
            Program::new(
                &g,
                "#define MASK\n",
                &[common, vertex],
                &[shader!("mask.frag")],
            )
        };
        let screen = |fragment| Program::new(&g, "", &[shader!("screen.vert")], &[fragment]);
        let models = g.create_buffer().unwrap();
        g.bind_buffer(Gl::ARRAY_BUFFER, Some(&models));
        g.buffer_data_with_u8_array(Gl::ARRAY_BUFFER, models::DATA, Gl::STATIC_DRAW);
        let sun_map = texture(&g, Gl::DEPTH_COMPONENT24, SHADOW, SHADOW, Gl::LINEAR);
        g.tex_parameteri(
            Gl::TEXTURE_2D,
            Gl::TEXTURE_COMPARE_MODE,
            Gl::COMPARE_REF_TO_TEXTURE as i32,
        );
        let sun = g.create_framebuffer().unwrap();
        g.bind_framebuffer(Gl::FRAMEBUFFER, Some(&sun));
        attach(&g, Gl::DEPTH_ATTACHMENT, &sun_map);
        g.depth_func(Gl::LEQUAL);
        matter(&g);
        let raw = g.create_sampler().unwrap();
        for k in [Gl::TEXTURE_MIN_FILTER, Gl::TEXTURE_MAG_FILTER] {
            g.sampler_parameteri(&raw, k, Gl::NEAREST as i32);
        }
        for k in [Gl::TEXTURE_WRAP_S, Gl::TEXTURE_WRAP_T] {
            g.sampler_parameteri(&raw, k, Gl::CLAMP_TO_EDGE as i32);
        }
        let heavens = [0, 1].map(|_| {
            let t = leveled(&g, hdr, SKY, SKY / 2, Gl::LINEAR, SKY_LEVELS);
            // East and west of the picture meet.
            g.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_WRAP_S, Gl::REPEAT as i32);
            t
        });
        let base = Batch::new(&g);
        Self {
            weather: weather::Weather::new(&g),
            decals: Decals::new(&g),
            around: LampMaps::new(&g, &models, &base),
            lamped: vec![],
            bounced: None,
            hdr,
            scene: [
                scene(shader!("world.vert"), &lamps_head),
                scene(shader!("model.vert"), &lamps_head),
            ],
            mirrors: [
                scene(shader!("world.vert"), "#define MIRROR\n"),
                scene(shader!("model.vert"), "#define MIRROR\n"),
            ],
            casters: [
                casters(shader!("world.vert")),
                casters(shader!("model.vert")),
            ],
            masks: [masks(shader!("world.vert")), masks(shader!("model.vert"))],
            outline: screen(shader!("outline.frag")),
            heat: Program::new(
                &g,
                "",
                &[common, shader!("heat.vert")],
                &[common, shader!("heat.frag")],
            ),
            hot: Batch::new(&g),
            plumes: Mesh::default(),
            puff: Program::new(
                &g,
                "precision highp sampler2DShadow;\n",
                &[common, shader!("puff.vert")],
                &[common, shader!("puff.frag")],
            ),
            occlusion: Program::new(
                &g,
                "precision highp sampler2DShadow;\n",
                &[shader!("screen.vert")],
                &[common, shader!("occlusion.frag")],
            ),
            shade: screen(shader!("shade.frag")),
            fog: Program::new(
                &g,
                &format!("precision highp sampler2DShadow;\n{lamps_head}"),
                &[shader!("screen.vert")],
                &[common, shader!("fog.frag")],
            ),
            veil: screen(shader!("veil.frag")),
            sky: Program::new(
                &g,
                "",
                &[shader!("screen.vert")],
                &[common, shader!("sky.frag")],
            ),
            filter: screen(shader!("filter.frag")),
            moving: Program::new(
                &g,
                "",
                &[common, shader!("move.vert")],
                &[shader!("move.frag")],
            ),
            focus: screen(shader!("focus.frag")),
            down: screen(shader!("down.frag")),
            up: screen(shader!("up.frag")),
            grade: screen(shader!("grade.frag")),
            empty: g.create_vertex_array().unwrap(),
            sun,
            sun_map,
            raw,
            heavens,
            painted: None,
            moved: Batch::new(&g),
            base,
            props: Crowd::new(&g, &models),
            dyns: Batch::new(&g),
            crowd: Crowd::new(&g, &models),
            puffs: Batch::new(&g),
            traced: (Batch::new(&g), Crowd::new(&g, &models)),
            blood: Batch::new(&g),
            screen: None,
            full: true,
            rich: true,
            scratch: vec![],
            cast: Cast::new(),
            g,
        }
    }
    /// Sculpts for this many seconds, so that nobody has to wait for it later.
    pub fn rehearse(&mut self, seconds: f32) {
        self.cast.rehearse(&self.g, seconds);
    }
    #[cfg(feature = "atelier")]
    pub fn resculpt(&mut self, src: &str) {
        self.cast.atelier = Atelier::new(src);
        heroes::SKETCH.with_borrow_mut(|e| e.clone_from(&self.cast.atelier.eyes));
        for n in 0..heroes::CLAYS {
            self.cast.drop(&self.g, n);
        }
    }
    pub fn gl(&self) -> &Gl {
        &self.g
    }
    pub fn load(&mut self, scene: &mut Mesh, level: Level, wet: f32) {
        self.weather.reset(level, wet);
        self.base.send(&self.g, scene);
        self.props.send(&self.g, &scene.1, &mut self.scratch);
        self.around.load(&self.g, scene);
    }
    /// Bring the scenery up to date after `changed` ranges of its vertex data did.
    pub fn patch(&mut self, scene: &Mesh, changed: &[std::ops::Range<usize>]) {
        self.weather.dirty = true;
        self.base.patch(&self.g, scene, changed);
        self.around.lamps.reset();
    }
    /// Light that bounced in another arena is of no use here.
    pub fn forget(&mut self) {
        if let Some(old) = self.bounced.take() {
            for t in &old.images {
                self.g.delete_texture(Some(t));
            }
        }
    }
    pub fn bounce(&mut self, v: &bounce::Volume, t: f32) {
        let since = self.bounced.as_ref().map_or(t, |b| b.since);
        self.forget();
        let g = &self.g;
        let [w, h, d] = v.size.map(|n| n as i32);
        let images = [(BOUNCED, &v.light), (BOUNCED + 1, &v.lean)].map(|(unit, data)| {
            g.active_texture(Gl::TEXTURE0 + unit);
            let image = g.create_texture().unwrap();
            g.bind_texture(Gl::TEXTURE_3D, Some(&image));
            g.tex_storage_3d(Gl::TEXTURE_3D, 1, Gl::RGBA16F, w, h, d);
            for (k, v) in [
                (Gl::TEXTURE_MIN_FILTER, Gl::LINEAR),
                (Gl::TEXTURE_MAG_FILTER, Gl::LINEAR),
                (Gl::TEXTURE_WRAP_S, Gl::CLAMP_TO_EDGE),
                (Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE),
                (Gl::TEXTURE_WRAP_R, Gl::CLAMP_TO_EDGE),
            ] {
                g.tex_parameteri(Gl::TEXTURE_3D, k, v as i32);
            }
            // The data is copied synchronously before any further Wasm allocations.
            unsafe {
                let view = js_sys::Float32Array::view(data);
                g.tex_sub_image_3d_with_opt_array_buffer_view(
                    Gl::TEXTURE_3D,
                    0,
                    0,
                    0,
                    0,
                    w,
                    h,
                    d,
                    Gl::RGBA,
                    Gl::FLOAT,
                    Some(&view),
                )
                .unwrap();
            }
            image
        });
        g.active_texture(Gl::TEXTURE0);
        self.bounced = Some(Bounced {
            images,
            // Points lie in the middle of their texels.
            from: std::array::from_fn(|i| v.from[i] - v.step[i] * 0.5),
            span: std::array::from_fn(|i| v.step[i] * v.size[i] as f32),
            since,
        });
    }
    pub fn load_props(&mut self, scene: &mut Mesh) {
        self.props.send(&self.g, &scene.1, &mut self.scratch);
        self.weather.dirty = true;
        self.around.load_props(scene);
    }
    fn lit(&self, p: &Program, v: &View, sun: &[f32; 16]) {
        let g = &self.g;
        g.use_program(Some(&p.0));
        let e = v.env;
        g.uniform4f(p.at("cam"), v.cam.0, v.cam.1, 2. / v.span.0, 2. / v.span.1);
        g.uniform1f(p.at("time"), v.time % 3600.);
        g.uniform1f(p.at("tick"), v.tick);
        for (name, c) in [
            ("sunDir", e.sun),
            ("sunColor", e.sun_color),
            ("skyColor", e.sky),
            ("groundColor", e.ground),
        ] {
            g.uniform3f(p.at(name), c[0], c[1], c[2]);
        }
        g.uniform1i(p.at("lightCount"), v.lights.len() as i32);
        if !v.lights.is_empty() {
            let mut at = vec![];
            let mut color = vec![];
            for l in v.lights {
                at.extend([l.at[0], l.at[1], l.at[2], l.reach]);
                color.extend(l.color);
            }
            g.uniform4fv_with_f32_array(p.at("lightAt"), &at);
            g.uniform3fv_with_f32_array(p.at("lightColor"), &color);
            if self.lamped.len() == v.lights.len() {
                g.uniform2fv_with_f32_array(p.at("lampShade"), self.lamped.as_flattened());
            }
        }
        g.uniform1i(p.at("ringCount"), v.rings.len() as i32);
        if !v.rings.is_empty() {
            g.uniform4fv_with_f32_array(p.at("rings"), v.rings.as_flattened());
        }
        g.uniform2f(p.at("zone"), v.zone.0, v.zone.1);
        g.uniform1f(p.at("cutaway"), f32::from(u8::from(v.cutaway)));
        self.weather_light(p, v);
        g.uniform1f(p.at("wet"), e.wet);
        g.uniform1f(p.at("night"), (e.lamps * 0.45).min(1.));
        g.uniform_matrix4fv_with_f32_array(p.at("sunView"), false, sun);
        let (reach, deep) = sun_reach(v);
        g.uniform2f(p.at("sunSpan"), reach, deep);
        g.uniform1i(p.at("shadowRaw"), RAW as i32);
        g.uniform1i(p.at("around"), AROUND as i32);
        g.uniform1i(p.at("reflected"), REFLECTED as i32);
        let rich = self.full && self.rich;
        g.uniform1f(p.at("rich"), f32::from(u8::from(rich || v.studio)));
        let mirrored = rich && v.mirror && !v.studio;
        g.uniform1f(p.at("mirrored"), f32::from(u8::from(mirrored)));
        g.uniform1f(p.at("bias"), if v.studio { 0.3 } else { 1. });
        g.uniform1i(p.at("shadowMap"), 0);
        g.uniform1i(p.at("lampMap"), LAMPLIGHT as i32);
        g.uniform1i(p.at("bounceLight"), BOUNCED as i32);
        g.uniform1i(p.at("bounceLean"), BOUNCED as i32 + 1);
        let bounced = self.bounced.as_ref().filter(|_| !v.studio);
        if let Some(b) = bounced {
            g.uniform3fv_with_f32_array(p.at("bounceFrom"), &b.from);
            g.uniform3fv_with_f32_array(p.at("bounceSpan"), &b.span);
        }
        let share = bounced.map_or(0., |b| ((v.time - b.since) / 1.5).clamp(0., 1.));
        g.uniform1f(p.at("bounced"), share);
        g.uniform1i(p.at("tones"), TONES as i32);
        g.uniform1i(p.at("forms"), TONES as i32 + 1);
    }
    fn image(&self, p: &Program, unit: u32, name: &str, t: &WebGlTexture) {
        self.g.active_texture(Gl::TEXTURE0 + unit);
        self.g.bind_texture(Gl::TEXTURE_2D, Some(t));
        self.g.uniform1i(p.at(name), unit as i32);
    }
    fn fill(&self) {
        self.g.bind_vertex_array(Some(&self.empty));
        self.g.draw_arrays(Gl::TRIANGLES, 0, 3);
    }
    /// Paints the sky for this hour and blurs it for every roughness. Once per arena.
    fn paint_sky(&mut self, v: &View, sun: &[f32; 16]) {
        let e = v.env;
        let hour = [e.sun, e.sun_color, e.sky, e.ground];
        if self.painted == Some(hour) {
            return;
        }
        self.painted = Some(hour);
        let g = &self.g;
        g.disable(Gl::DEPTH_TEST);
        g.disable(Gl::BLEND);
        let frame = g.create_framebuffer().unwrap();
        g.bind_framebuffer(Gl::FRAMEBUFFER, Some(&frame));
        attach(g, Gl::COLOR_ATTACHMENT0, &self.heavens[0]);
        g.viewport(0, 0, SKY, SKY / 2);
        self.lit(&self.sky, v, sun);
        self.fill();
        let p = &self.filter;
        g.use_program(Some(&p.0));
        self.image(p, 0, "image", &self.heavens[0]);
        g.generate_mipmap(Gl::TEXTURE_2D);
        for level in 0..SKY_LEVELS {
            g.framebuffer_texture_2d(
                Gl::FRAMEBUFFER,
                Gl::COLOR_ATTACHMENT0,
                Gl::TEXTURE_2D,
                Some(&self.heavens[1]),
                level,
            );
            g.viewport(0, 0, SKY >> level, (SKY / 2) >> level);
            let matt = level == SKY_LEVELS - 1;
            let rough = level as f32 / (SKY_LEVELS - 2) as f32;
            g.uniform1f(p.at("rough"), if matt { -1. } else { rough });
            self.fill();
        }
        g.delete_framebuffer(Some(&frame));
    }
    /// Draws what the lights with a slot see. The casters are ready for the sun.
    fn lamp_shadows(&mut self, v: &View, m: &Mesh, sun: &[f32; 16]) {
        self.lamped.clear();
        if !(self.full && self.rich) || v.studio {
            self.lamped.resize(v.lights.len(), [-1., 0.]);
            return;
        }
        self.lamped = self.around.lamps.assign(v.lights, v.cam, v.time);
        let g = self.g.clone();
        // Who stands where, once for all lights.
        let folk: Vec<_> = m.1.iter().map(|i| (i, self.around.ball(i))).collect();
        let a = &mut self.around;
        a.crowd.spans.clear();
        self.scratch.clear();
        let mut loose: Vec<f32> = vec![];
        let mut jobs = vec![];
        for (n, slot) in a.lamps.slots.iter_mut().enumerate() {
            let Some(s) = slot else { continue };
            let at = s.at;
            let flat = V(at[0], at[2]);
            let away = |p: Pt| (V(p[0], p[2]) - flat).len();
            let stale = std::mem::take(&mut s.stale);
            let mut few = |list: &mut dyn Iterator<Item = &Instance>| {
                let list: Vec<Instance> = list.copied().collect();
                a.crowd.add(&list, &mut self.scratch)
            };
            let props: [_; lamps::FACES] = std::array::from_fn(|f| {
                few(&mut a
                    .props
                    .iter()
                    .filter(|(_, p, r)| {
                        stale && away(*p) - r < lamps::FAR && lamps::touches(at, f, *p, *r)
                    })
                    .map(|(i, ..)| i))
            });
            let near: [_; lamps::FACES] = std::array::from_fn(|f| {
                few(&mut folk
                    .iter()
                    .filter(|(_, (p, r))| {
                        away(*p) - r < lamps::NEAR_FOLK && lamps::touches(at, f, *p, *r)
                    })
                    .map(|(i, _)| *i))
            });
            let first = loose.len() / 6;
            for t in m.0.chunks_exact(18) {
                if away([t[0], t[1], t[2]]) < lamps::NEAR_FOLK && lamps::casts(t) {
                    loose.extend_from_slice(t);
                }
            }
            let some = first..loose.len() / 6;
            let busy = !some.is_empty() || near.iter().any(|r| !r.is_empty());
            let wipe = stale || busy || s.used;
            s.used = busy;
            jobs.push((n, at, stale, wipe, props, near, some));
        }
        if jobs.is_empty() {
            return;
        }
        a.crowd.upload(&g, &self.scratch);
        g.bind_buffer(Gl::ARRAY_BUFFER, Some(&a.loose.1));
        // Buffer data is copied synchronously before any further Wasm allocations.
        unsafe {
            let view = js_sys::Float32Array::view(&loose);
            g.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &view, Gl::DYNAMIC_DRAW);
        }
        g.active_texture(Gl::TEXTURE0 + LAMPLIGHT);
        g.bind_texture(Gl::TEXTURE_2D, None);
        g.active_texture(Gl::TEXTURE0);
        for c in &self.casters {
            self.lit(c, v, sun);
        }
        let a = &self.around;
        let aim = |c: &Program, slot: usize, at: Pt, face: usize| {
            let [x, y, w, h] = tile(slot, Some(face));
            g.viewport(x, y, w, h);
            g.uniform_matrix4fv_with_f32_array(c.at("sunView"), false, &lamps::side(at, face));
        };
        g.enable(Gl::SCISSOR_TEST);
        g.bind_framebuffer(Gl::FRAMEBUFFER, Some(&a.still.0));
        for (n, at, _, _, props, ..) in jobs.iter().filter(|j| j.2) {
            let [x, y, w, h] = tile(*n, None);
            g.scissor(x, y, w, h);
            g.clear(Gl::DEPTH_BUFFER_BIT);
            g.use_program(Some(&self.casters[0].0));
            g.bind_vertex_array(Some(&a.vao));
            let mut runs = a.cells.runs(V(at[0], at[2]), lamps::FAR);
            runs.push(a.cells.wide);
            for face in 0..lamps::FACES {
                aim(&self.casters[0], *n, *at, face);
                for &(first, count) in &runs {
                    g.draw_elements_with_i32(
                        Gl::TRIANGLES,
                        count as i32,
                        Gl::UNSIGNED_INT,
                        first as i32 * 4,
                    );
                }
            }
            g.use_program(Some(&self.casters[1].0));
            for (face, spans) in props.iter().enumerate() {
                aim(&self.casters[1], *n, *at, face);
                a.crowd.some(&g, &self.cast, spans.clone());
            }
        }
        g.disable(Gl::SCISSOR_TEST);
        g.bind_framebuffer(Gl::READ_FRAMEBUFFER, Some(&a.still.0));
        g.bind_framebuffer(Gl::DRAW_FRAMEBUFFER, Some(&a.live.0));
        for (n, ..) in jobs.iter().filter(|j| j.3) {
            let [x, y, w, h] = tile(*n, None);
            let (r, t) = (x + w, y + h);
            g.blit_framebuffer(x, y, r, t, x, y, r, t, Gl::DEPTH_BUFFER_BIT, Gl::NEAREST);
        }
        g.bind_framebuffer(Gl::FRAMEBUFFER, Some(&a.live.0));
        for (n, at, _, _, _, near, some) in &jobs {
            if !some.is_empty() {
                g.use_program(Some(&self.casters[0].0));
                g.bind_vertex_array(Some(&a.loose.0));
                for face in 0..lamps::FACES {
                    aim(&self.casters[0], *n, *at, face);
                    g.draw_arrays(Gl::TRIANGLES, some.start as i32, some.len() as i32);
                }
            }
            g.use_program(Some(&self.casters[1].0));
            for (face, spans) in near.iter().enumerate().filter(|s| !s.1.is_empty()) {
                aim(&self.casters[1], *n, *at, face);
                a.crowd.some(&g, &self.cast, spans.clone());
            }
        }
    }
    /// Draws the dynamic mesh and its models. Particles come separately.
    pub fn frame(
        &mut self,
        v: &View,
        m: &mut Mesh,
        puffs: &Mesh,
        marks: &mut Mesh,
        pools: &Pools,
        scars: &[[f32; 8]],
    ) {
        let g = self.g.clone();
        let (w, h) = (g.drawing_buffer_width(), g.drawing_buffer_height());
        if self
            .screen
            .as_ref()
            .is_none_or(|s| s.size != (w, h) || s.full != self.full)
        {
            if let Some(old) = self.screen.take() {
                old.free(&g);
            }
            self.screen = Some(Screen::new(&g, self.hdr, w, h, self.full));
        }
        self.cast.ready(&g, &mut m.1);
        self.dyns.send(&g, m);
        self.crowd.send(&g, &m.1, &mut self.scratch);
        self.puffs.send(&g, puffs);
        self.traced.0.send(&g, marks);
        self.traced.1.send(&g, &marks.1, &mut self.scratch);
        if v.pan.is_some() {
            self.moved.send(&g, v.moves);
        }
        let sun = sun_view(v);
        self.paint_sky(v, &sun);
        g.active_texture(Gl::TEXTURE0 + AROUND);
        g.bind_texture(Gl::TEXTURE_2D, Some(&self.heavens[1]));
        g.enable(Gl::DEPTH_TEST);
        g.disable(Gl::BLEND);
        g.active_texture(Gl::TEXTURE0);
        g.bind_texture(Gl::TEXTURE_2D, None);

        self.roofs(v);
        self.bind_roofs();
        g.active_texture(Gl::TEXTURE0);
        g.bind_framebuffer(Gl::FRAMEBUFFER, Some(&self.sun));
        g.viewport(0, 0, SHADOW, SHADOW);
        g.clear(Gl::DEPTH_BUFFER_BIT);
        // The scene shaders place vertices with the camera. For the sun they
        // read this matrix instead.
        self.lit(&self.casters[0], v, &sun);
        if !v.studio {
            self.base.draw(&g);
        }
        self.dyns.draw(&g);
        self.lit(&self.casters[1], v, &sun);
        if !v.studio {
            self.props.draw(&g, &self.cast);
        }
        self.crowd.draw(&g, &self.cast);

        self.lamp_shadows(v, m, &sun);
        let s = self.screen.as_ref().unwrap();
        g.active_texture(Gl::TEXTURE0 + LAMPLIGHT);
        g.bind_texture(Gl::TEXTURE_2D, Some(&self.around.live.1));

        g.bind_sampler(RAW, Some(&self.raw));
        g.active_texture(Gl::TEXTURE0 + RAW);
        g.bind_texture(Gl::TEXTURE_2D, Some(&self.sun_map));
        g.active_texture(Gl::TEXTURE0);
        g.bind_texture(Gl::TEXTURE_2D, Some(&self.sun_map));
        if self.full && self.rich && v.mirror && !v.studio {
            s.mirror.bind(&g);
            g.clear_color(0., 0., 0., 0.);
            g.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
            self.lit(&self.mirrors[1], v, &sun);
            g.uniform1f(self.mirrors[1].at("cutaway"), 0.);
            self.props.draw(&g, &self.cast);
            self.crowd.draw(&g, &self.cast);
            self.lit(&self.mirrors[0], v, &sun);
            g.uniform1f(self.mirrors[0].at("cutaway"), 0.);
            self.base.draw(&g);
            self.dyns.draw(&g);
            g.active_texture(Gl::TEXTURE0 + REFLECTED);
            g.bind_texture(Gl::TEXTURE_2D, Some(&s.mirror.image));
            g.generate_mipmap(Gl::TEXTURE_2D);
            g.active_texture(Gl::TEXTURE0);
        }

        g.bind_framebuffer(Gl::FRAMEBUFFER, Some(&s.multi));
        g.viewport(0, 0, w, h);
        let [r, gr, b] = v.env.backdrop;
        g.clear_color(r, gr, b, 1.);
        g.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
        g.bind_texture(Gl::TEXTURE_2D, Some(&self.sun_map));
        self.lit(&self.scene[1], v, &sun);
        if !v.studio {
            self.winter(&self.scene[1], v.cutaway);
            self.props.draw(&g, &self.cast);
            self.winter(&self.scene[1], false);
        }
        self.crowd.draw(&g, &self.cast);
        self.lit(&self.scene[0], v, &sun);
        if !v.studio {
            self.winter(&self.scene[0], v.cutaway);
            self.base.draw(&g);
            self.winter(&self.scene[0], false);
        }
        g.enable(Gl::BLEND);
        g.blend_func(Gl::SRC_ALPHA, Gl::ONE_MINUS_SRC_ALPHA);
        g.depth_mask(false);
        if !v.studio {
            pools.draw(&g, &self.blood);
        }
        g.depth_mask(true);
        self.dyns.draw(&g);
        g.disable(Gl::BLEND);

        g.bind_framebuffer(Gl::READ_FRAMEBUFFER, Some(&s.multi));
        g.bind_framebuffer(Gl::DRAW_FRAMEBUFFER, Some(&s.resolve));
        g.blit_framebuffer(
            0,
            0,
            w,
            h,
            0,
            0,
            w,
            h,
            Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT,
            Gl::NEAREST,
        );
        g.disable(Gl::DEPTH_TEST);
        if self.full {
            s.occlusion.bind(&g);
            let p = &self.occlusion;
            self.lit(p, v, &sun);
            g.active_texture(Gl::TEXTURE0);
            g.bind_texture(Gl::TEXTURE_2D, Some(&self.sun_map));
            g.uniform1f(p.at("size"), if v.studio { 0.3 } else { 1. });
            self.image(p, 1, "depth", &s.depth);
            self.fill();
            s.scene.bind(&g);
            g.enable(Gl::BLEND);
            g.blend_func(Gl::DST_COLOR, Gl::ZERO);
            let p = &self.shade;
            g.use_program(Some(&p.0));
            self.image(p, 0, "depth", &s.depth);
            self.image(p, 1, "occlusion", &s.occlusion.image);
            self.fill();
        }
        // Outline the fighters. The mask only keeps what the scenery leaves in sight,
        // and smoke still covers the result.
        s.mask.bind(&g);
        g.disable(Gl::BLEND);
        g.clear_color(0., 0., 0., 0.);
        g.clear(Gl::COLOR_BUFFER_BIT);
        g.enable(Gl::DEPTH_TEST);
        g.depth_mask(false);
        g.active_texture(Gl::TEXTURE0);
        g.bind_texture(Gl::TEXTURE_2D, None);
        self.lit(&self.masks[0], v, &sun);
        self.traced.0.draw(&g);
        self.lit(&self.masks[1], v, &sun);
        self.traced.1.draw(&g, &self.cast);
        g.depth_mask(true);
        g.disable(Gl::DEPTH_TEST);
        s.scene.bind(&g);
        g.enable(Gl::BLEND);
        g.blend_func(Gl::SRC_ALPHA, Gl::ONE_MINUS_SRC_ALPHA);
        if !scars.is_empty() {
            let p = &self.decals.program;
            g.use_program(Some(&p.0));
            self.image(p, 0, "mask", &s.mask.image);
            self.image(p, 1, "depth", &s.depth);
            g.uniform1i(p.at("detailed"), self.full as i32);
            self.decals.draw(&g, v, scars);
        }
        self.precipitate(v, s, &sun);
        let p = &self.outline;
        g.use_program(Some(&p.0));
        self.image(p, 0, "mask", &s.mask.image);
        g.uniform1f(p.at("width"), (s.size.1 as f32 / 960.).clamp(1., 2.2));
        self.fill();
        if self.full && !v.studio {
            s.fog.bind(&g);
            g.disable(Gl::BLEND);
            self.lit(&self.fog, v, &sun);
            g.uniform1f(self.fog.at("haze"), v.env.haze);
            g.active_texture(Gl::TEXTURE0);
            g.bind_texture(Gl::TEXTURE_2D, Some(&self.sun_map));
            self.image(&self.fog, 1, "depth", &s.depth);
            self.fill();
            s.scene.bind(&g);
            g.enable(Gl::BLEND);
            g.blend_func(Gl::ONE, Gl::SRC_ALPHA);
            g.use_program(Some(&self.veil.0));
            self.image(&self.veil, 0, "image", &s.fog.image);
            self.fill();
        }
        let detailed = self.full && self.rich && !v.studio;
        if detailed {
            heat::gather(&mut self.plumes, puffs, v.cam, v.span);
        }
        let hot = detailed && !self.plumes.0.is_empty();
        if hot {
            // Occlusion has already been multiplied into the scene. Borrow
            // its half-size RGBA8 target until the end of the frame.
            s.occlusion.bind(&g);
            g.clear_color(0., 0., 0., 0.);
            g.clear(Gl::COLOR_BUFFER_BIT);
            g.enable(Gl::BLEND);
            g.blend_func(Gl::ONE, Gl::ONE_MINUS_SRC_ALPHA);
            let p = &self.heat;
            g.use_program(Some(&p.0));
            g.uniform4f(p.at("cam"), v.cam.0, v.cam.1, 2. / v.span.0, 2. / v.span.1);
            g.uniform1f(p.at("time"), v.time % 3600.);
            self.image(p, 1, "depth", &s.depth);
            self.hot.send(&g, &self.plumes);
            self.hot.draw(&g);
            s.scene.bind(&g);
        }
        if self.puffs.2 > 0 {
            g.enable(Gl::BLEND);
            g.blend_func(Gl::ONE, Gl::ONE_MINUS_SRC_ALPHA);
            self.lit(&self.puff, v, &sun);
            g.active_texture(Gl::TEXTURE0);
            g.bind_texture(Gl::TEXTURE_2D, Some(&self.sun_map));
            self.image(&self.puff, 1, "depth", &s.depth);
            self.image(&self.puff, 2, "heatMap", &s.occlusion.image);
            self.image(&self.puff, 8, "mask", &s.mask.image);
            g.uniform1i(self.puff.at("hot"), hot as i32);
            self.puffs.draw(&g);
        }
        g.disable(Gl::BLEND);

        s.soft.bind(&g);
        let p = &self.focus;
        g.use_program(Some(&p.0));
        // The ground recedes by .656/.755 of a unit per unit up the screen.
        let edge = v.span.1 * 0.5 * C / S;
        let sharp = (edge * 0.52).max(v.deep);
        g.uniform3f(p.at("focus"), v.focus * S, sharp, edge * 0.8);
        g.uniform1f(
            p.at("radius"),
            if self.full && !v.studio {
                s.size.1 as f32 * 0.0045
            } else {
                0.
            },
        );
        self.image(p, 0, "image", &s.scene.image);
        self.image(p, 1, "depth", &s.depth);
        self.fill();

        let p = &self.down;
        g.use_program(Some(&p.0));
        for i in 0..BLOOM {
            s.bloom[i].bind(&g);
            g.uniform1f(p.at("threshold"), if i == 0 { 0.85 } else { 0. });
            let from = if i == 0 { &s.scene } else { &s.bloom[i - 1] };
            self.image(p, 0, "image", &from.image);
            self.fill();
        }
        let p = &self.up;
        g.use_program(Some(&p.0));
        g.enable(Gl::BLEND);
        g.blend_func(Gl::ONE, Gl::ONE);
        for i in (1..BLOOM).rev() {
            s.bloom[i - 1].bind(&g);
            self.image(p, 0, "image", &s.bloom[i].image);
            self.fill();
        }
        g.disable(Gl::BLEND);

        let pan = v.pan.filter(|_| self.full && !v.studio);
        if pan.is_some() {
            s.moves.bind(&g);
            g.clear_color(0., 0., 0., 0.);
            g.clear(Gl::COLOR_BUFFER_BIT);
            self.lit(&self.moving, v, &sun);
            self.moved.draw(&g);
        }
        g.bind_framebuffer(Gl::FRAMEBUFFER, None);
        g.viewport(0, 0, w, h);
        let p = &self.grade;
        g.use_program(Some(&p.0));
        self.image(p, 0, "image", &s.scene.image);
        self.image(p, 1, "bloom", &s.bloom[0].image);
        self.image(p, 2, "blurred", &s.soft.image);
        self.image(p, 8, "mask", &s.mask.image);
        self.image(p, 9, "moves", &s.moves.image);
        self.image(p, 13, "heatMap", &s.occlusion.image);
        g.uniform1i(p.at("hot"), hot as i32);
        let way = screen(pan.unwrap_or(V(0., 0.)), 0.);
        g.uniform2f(p.at("pan"), -way.0 / v.span.0, way.1 / v.span.1);
        g.uniform1f(p.at("shutter"), f32::from(u8::from(pan.is_some())));
        g.uniform1f(p.at("exposure"), v.env.exposure);
        g.uniform1f(p.at("time"), v.time % 60.);
        for (name, c) in [
            ("shadowsTint", v.env.tints[0]),
            ("lightsTint", v.env.tints[1]),
        ] {
            g.uniform3f(p.at(name), c[0], c[1], c[2]);
        }
        self.fill();
    }
}
/// Half the width and half the depth of what the sun's map covers.
fn sun_reach(v: &View) -> (f32, f32) {
    let reach = (v.span.0 * 0.5).hypot(v.span.1 * 0.5 / S) + if v.studio { 0.6 } else { 5. };
    (reach, 90. + reach)
}
/// Orthographic view from the sun around everything on screen, moved in whole
/// shadow texels so edges do not crawl as the camera pans.
fn sun_view(v: &View) -> [f32; 16] {
    let l = v.env.sun;
    let r = {
        let n = l[0].hypot(l[2]);
        [l[2] / n, 0., -l[0] / n]
    };
    let u = [
        l[1] * r[2] - l[2] * r[1],
        l[2] * r[0] - l[0] * r[2],
        l[0] * r[1] - l[1] * r[0],
    ];
    let (reach, deep) = sun_reach(v);
    let texel = 2. * reach / SHADOW as f32;
    let along = |a: Pt| v.cam.0 * a[0] + v.cam.1 * a[2];
    let snap = |a: Pt| (along(a) / texel).round() * texel / reach;
    let row = |a: Pt, k: f32| a.map(|x| x / k);
    let (x, y, z) = (row(r, reach), row(u, reach), row(l, -deep));
    [
        x[0],
        y[0],
        z[0],
        0.,
        x[1],
        y[1],
        z[1],
        0.,
        x[2],
        y[2],
        z[2],
        0.,
        -snap(r),
        -snap(u),
        along(l) / deep,
        1.,
    ]
}
#[test]
fn sun_view_keeps_the_screen_inside_the_shadow_map() {
    for level in Level::ALL.into_iter().chain(Level::CAMPAIGN_ONLY) {
        let env = Env::of(level);
        let v = View {
            cam: V(12.3, -7.1),
            span: V(40., 26.),
            time: 0.,
            tick: 0.,
            zone: V(0., 0.),
            cutaway: false,
            env: &env,
            lights: &[],
            focus: 0.,
            deep: 0.,
            rings: &[],
            mirror: false,
            pan: None,
            moves: &Mesh::default(),
            studio: false,
        };
        let m = sun_view(&v);
        for (x, y, h) in [
            (-20., -13., 0.),
            (20., 13., 0.),
            (20., -13., 3.),
            (0., 0., 11.),
        ] {
            let q = v.cam + unproject(V(x, y));
            let p = [q.0, h, q.1, 1.];
            for row in 0..3 {
                let c: f32 = (0..4).map(|i| m[i * 4 + row] * p[i]).sum();
                assert!(c.abs() < 1., "{level:?} {row} {c}");
            }
        }
    }
}
