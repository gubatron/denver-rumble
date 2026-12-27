// Sculpts the champions while the game loads. Each piece is a list of soft shapes
// that melt into each other like clay, written in the .clay files and turned into a
// mesh here, so that detailed figures add next to nothing to the download.
use super::Pt;
use super::models::Pose;
use std::collections::HashMap;

/// Everything a champion is assembled from, as named in the .clay files.
pub(super) const PARTS: [&str; 15] = [
    "HEAD", "BODY", "ARM", "FORE", "THIGH", "SHIN", "FOOT", "CAPE", "EYE", "LID", "BROW", "SAW",
    "TOOTH", "FLAMER", "TANKS",
];
/// Bytes per vertex, the same layout as the baked models.
const VERTEX: usize = 20;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Op {
    Add,
    Cut,
    Keep,
}
#[derive(Clone, Copy, Debug)]
enum Form {
    /// Radii.
    Ball(Pt),
    /// The far end, relative, then a radius for each end.
    Cap(Pt, f32, f32),
    /// Half sizes and the rounding of the edges.
    Slab(Pt, f32),
    /// Ring radius and thickness, around the up axis.
    Ring(f32, f32),
}
#[derive(Clone, Copy, Debug)]
struct Shape {
    form: Form,
    at: Pt,
    /// Rows turn a point into the shape's own space.
    turn: Option<[Pt; 3]>,
    op: Op,
    /// How far it melts into what is there.
    soft: f32,
    /// Thicker all around by this much.
    grow: f32,
}
fn dot(a: Pt, b: Pt) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn len(a: Pt) -> f32 {
    dot(a, a).sqrt()
}
fn sub(a: Pt, b: Pt) -> Pt {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: Pt, b: Pt, k: f32) -> Pt {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}
impl Shape {
    fn far(&self, p: Pt) -> f32 {
        self.bare(p) - self.grow
    }
    fn bare(&self, p: Pt) -> f32 {
        let mut q = sub(p, self.at);
        if let Some(r) = &self.turn {
            q = [dot(r[0], q), dot(r[1], q), dot(r[2], q)];
        }
        match self.form {
            Form::Ball(r) => {
                if r[0] == r[1] && r[1] == r[2] {
                    return len(q) - r[0];
                }
                let a = [q[0] / r[0], q[1] / r[1], q[2] / r[2]];
                let b = [a[0] / r[0], a[1] / r[1], a[2] / r[2]];
                let (k, l) = (len(a), len(b));
                if l < 1e-6 {
                    return -r[0].min(r[1]).min(r[2]);
                }
                k * (k - 1.) / l
            }
            Form::Cap(b, r1, r2) => {
                let h = (dot(q, b) / dot(b, b).max(1e-9)).clamp(0., 1.);
                len(add(q, b, -h)) - (r1 + (r2 - r1) * h)
            }
            Form::Slab(h, r) => {
                let d = [
                    q[0].abs() - h[0] + r,
                    q[1].abs() - h[1] + r,
                    q[2].abs() - h[2] + r,
                ];
                len(d.map(|x| x.max(0.))) + d[0].max(d[1]).max(d[2]).min(0.) - r
            }
            Form::Ring(big, thin) => {
                let a = (q[0] * q[0] + q[1] * q[1]).sqrt() - big;
                (a * a + q[2] * q[2]).sqrt() - thin
            }
        }
    }
    /// A sphere around it.
    fn reach(&self) -> f32 {
        self.grow
            + match self.form {
                Form::Ball(r) => r[0].max(r[1]).max(r[2]),
                Form::Cap(b, r1, r2) => len(b) + r1.max(r2),
                Form::Slab(h, _) => len(h),
                Form::Ring(a, b) => a + b,
            }
    }
    /// Half of its thinnest side.
    fn thin(&self) -> f32 {
        self.grow
            + match self.form {
                Form::Ball(r) => r[0].min(r[1]).min(r[2]),
                Form::Cap(_, r1, r2) => r1.max(r2) * 1.001,
                Form::Slab(h, _) => h[0].min(h[1]).min(h[2]),
                Form::Ring(_, b) => b,
            }
    }
    fn cap(from: Pt, to: Pt, r1: f32, r2: f32, op: Op, soft: f32) -> Self {
        Self {
            form: Form::Cap(sub(to, from), r1, r2),
            at: from,
            turn: None,
            op,
            soft,
            grow: 0.,
        }
    }
}
/// Grooves combed into a piece: direction, how many per unit and how deep.
#[derive(Clone, Copy, Debug)]
struct Comb(Pt, f32, f32);
#[derive(Clone, Copy, Debug)]
struct Dab {
    at: Pt,
    r: f32,
    color: Pt,
    much: f32,
}
#[derive(Clone, Debug)]
struct Piece {
    color: Pt,
    kind: u8,
    cell: f32,
    /// Only worth drawing up close.
    fine: bool,
    shapes: Vec<Shape>,
    combs: Vec<Comb>,
    dabs: Vec<Dab>,
    locks: Option<Locks>,
}
fn melt(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0. {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.) / k;
    a.min(b) - h * h * k * 0.25
}
impl Piece {
    fn field(&self, p: Pt, list: &[u16]) -> f32 {
        let mut d = 1e3f32;
        for &i in list {
            let s = &self.shapes[i as usize];
            let e = s.far(p);
            d = match s.op {
                Op::Add => melt(d, e, s.soft),
                Op::Cut => -melt(-d, e, s.soft),
                Op::Keep => -melt(-d, -e, s.soft),
            };
        }
        for c in &self.combs {
            let along = dot(p, c.0) * c.1;
            let wander =
                0.8 * (p[0] * 13. + p[2] * 9.).sin() + 0.6 * (p[1] * 17. - p[2] * 7.).sin();
            d += c.2 * (along + wander).sin();
        }
        d
    }
    /// Where a line from the front first meets the surface, or comes closest to it.
    fn front(&self, y: f32, z: f32) -> f32 {
        let all: Vec<u16> = (0..self.shapes.len() as u16).collect();
        let mut x = 0.7;
        let mut best = (f32::MAX, x);
        while x > -0.5 {
            let d = self.field([x, y, z], &all);
            if d < best.0 {
                best = (d, x);
            }
            if d < 0.0005 {
                break;
            }
            x -= d.max(0.002) * 0.8;
        }
        best.1
    }
    fn tint(&self, p: Pt) -> Pt {
        let mut c = self.color;
        for d in &self.dabs {
            let u = (1. - len(sub(p, d.at)) / d.r).max(0.);
            let k = d.much * u * u * (3. - 2. * u);
            c = add(c, sub(d.color, c), k);
        }
        c
    }
    /// The piece as it can be shown with cells of this size.
    fn suited(&self, cell: f32) -> Self {
        let mut p = self.clone();
        // Grooves that are finer than the mesh would only make it lumpy.
        p.combs.retain(|c| c.1 * cell <= 1.6);
        // Nothing may be thinner than the mesh, or it falls to pieces.
        let least = cell * 0.62;
        for s in p.shapes.iter_mut().filter(|s| s.op == Op::Add) {
            if s.thin() < least * 0.999 {
                s.grow += (least - s.thin()).max(0.);
            }
        }
        p
    }
}
fn vertex(p: Pt, normal: Pt, c: Pt, kind: u8) -> [u8; VERTEX] {
    let mut v = [0u8; VERTEX];
    for i in 0..3 {
        v[i * 4..i * 4 + 4].copy_from_slice(&p[i].to_le_bytes());
        v[12 + i] = (normal[i] * 127.).round() as i8 as u8;
        v[16 + i] = (c[i] * 255.).round().clamp(0., 255.) as u8;
    }
    v[19] = kind;
    v
}
/// Cells along each side of a block that shares one list of shapes.
const B: usize = 4;
/// Puts the vertices and triangles of one piece together, one layer at a time.
struct Casting {
    piece: Piece,
    cell: f32,
    deep: f32,
    low: Pt,
    blocks: [usize; 3],
    n: [usize; 3],
    field: Vec<f32>,
    /// Which shapes matter in each block. Most of the space holds none.
    lists: Vec<Vec<u16>>,
    near: Vec<f32>,
    index: HashMap<u32, u32>,
    points: Vec<[u8; VERTEX]>,
    spots: Vec<Pt>,
    active: Vec<[usize; 3]>,
    /// Layers finished so far, over all three stages.
    done: usize,
}
/// Cells whose triangles are made in one go.
const BATCH: usize = 2048;
impl Casting {
    /// More `detail` means smaller triangles. None if there is nothing to see.
    fn new(piece: &Piece, detail: f32) -> Option<Self> {
        let cell = piece.cell / detail;
        let piece = piece.suited(cell);
        let deep: f32 = piece.combs.iter().map(|c| c.2.abs()).sum();
        let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
        for s in piece.shapes.iter().filter(|s| s.op == Op::Add) {
            // Long shapes get a snug box, so that thin hair does not fill space.
            let ends = match (s.form, s.turn) {
                (Form::Cap(b, r1, r2), None) => {
                    vec![(s.at, r1 + s.grow), (add(s.at, b, 1.), r2 + s.grow)]
                }
                _ => vec![(s.at, s.reach())],
            };
            for (c, r) in ends {
                for i in 0..3 {
                    low[i] = low[i].min(c[i] - r - s.soft * 0.3);
                    high[i] = high[i].max(c[i] + r + s.soft * 0.3);
                }
            }
        }
        if low[0] > high[0] {
            return None;
        }
        let low = low.map(|x| x - deep - cell * 1.5);
        let blocks: [usize; 3] = std::array::from_fn(|i| {
            ((high[i] + deep + cell * 1.5 - low[i]) / cell / B as f32).ceil() as usize
        });
        let n = blocks.map(|b| b * B);
        Some(Self {
            near: vec![0.; piece.shapes.len()],
            piece,
            cell,
            deep,
            low,
            blocks,
            n,
            field: vec![1.; n[0] * n[1] * n[2]],
            lists: vec![vec![]; blocks[0] * blocks[1] * blocks[2]],
            index: HashMap::new(),
            points: vec![],
            spots: vec![],
            active: vec![],
            done: 0,
        })
    }
    fn at(&self, x: usize, y: usize, z: usize) -> usize {
        (z * self.n[1] + y) * self.n[0] + x
    }
    fn place(&self, x: f32, y: f32, z: f32) -> Pt {
        let (low, cell) = (self.low, self.cell);
        [low[0] + x * cell, low[1] + y * cell, low[2] + z * cell]
    }
    fn block(&self, x: usize, y: usize, z: usize) -> usize {
        (z / B * self.blocks[1] + y / B) * self.blocks[0] + x / B
    }
    /// One more slice of the work. True when the piece is finished.
    fn step(&mut self, out: &mut Vec<u8>) -> bool {
        // A layer of blocks is a lot of work, so take it row by row.
        let rows = self.blocks[2] * self.blocks[1];
        let layers = self.n[2] - 1;
        let n = self.done;
        self.done += 1;
        if n < rows {
            self.fill(n % self.blocks[1], n / self.blocks[1]);
        } else if n < rows + layers {
            self.settle(n - rows);
        } else {
            let from = (n - rows - layers) * BATCH;
            self.join(from, out);
            return from + BATCH >= self.active.len();
        }
        false
    }
    /// Measures the distance to the surface in one row of blocks.
    fn fill(&mut self, by: usize, bz: usize) {
        let r = (B as f32 * 0.5 + 1.) * self.cell * 1.74 * 1.35 + self.deep;
        let mid = |b: usize| (b * B) as f32 + (B - 1) as f32 * 0.5;
        // Most strands of hair are far from the whole row.
        let row = self.place(0., mid(by), mid(bz));
        let close: Vec<usize> = (0..self.near.len())
            .filter(|&i| {
                let s = &self.piece.shapes[i];
                let Form::Cap(b, r1, r2) = s.form else {
                    return true;
                };
                let gap = |k: usize| {
                    let (a, b) = (s.at[k], s.at[k] + b[k]);
                    (a.min(b) - row[k]).max(row[k] - a.max(b)).max(0.)
                };
                s.op != Op::Add
                    || s.turn.is_some()
                    || gap(1).max(gap(2)) < r1.max(r2) + s.grow + s.soft + 3. * r
            })
            .collect();
        for bx in 0..self.blocks[0] {
            let c = self.place(mid(bx), mid(by), mid(bz));
            let mut least = f32::MAX;
            for &i in &close {
                let (s, d) = (&self.piece.shapes[i], &mut self.near[i]);
                *d = s.far(c);
                if s.op == Op::Add {
                    least = least.min(*d - s.soft * 0.25);
                }
            }
            if least > r {
                continue;
            }
            let list: Vec<u16> = close
                .iter()
                .copied()
                .filter(|&i| {
                    let (s, d) = (&self.piece.shapes[i], self.near[i]);
                    match s.op {
                        Op::Add => d < least + 2. * r + s.soft,
                        Op::Cut => d < r + s.soft,
                        Op::Keep => d > -r - s.soft,
                    }
                })
                .map(|i| i as u16)
                .collect();
            for z in bz * B..bz * B + B {
                for y in by * B..by * B + B {
                    for x in bx * B..bx * B + B {
                        let at = self.at(x, y, z);
                        let p = self.place(x as f32, y as f32, z as f32);
                        self.field[at] = self.piece.field(p, &list);
                    }
                }
            }
            let at = self.block(bx * B, by * B, bz * B);
            self.lists[at] = list;
        }
    }
    /// One vertex in every cell of a layer that the surface passes through.
    fn settle(&mut self, z: usize) {
        let cell = self.cell;
        for y in 0..self.n[1] - 1 {
            for x in 0..self.n[0] - 1 {
                let corner: [f32; 8] = std::array::from_fn(|i| {
                    self.field[self.at(x + (i & 1), y + (i >> 1 & 1), z + (i >> 2))]
                });
                let inside = corner.iter().filter(|&&v| v < 0.).count();
                if inside == 0 || inside == 8 {
                    continue;
                }
                let (mut sum, mut hits) = ([0f32; 3], 0.);
                for i in 0..8usize {
                    for axis in 0..3 {
                        let j = i | 1 << axis;
                        if j == i || (corner[i] < 0.) == (corner[j] < 0.) {
                            continue;
                        }
                        let mut q = [(i & 1) as f32, (i >> 1 & 1) as f32, (i >> 2) as f32];
                        q[axis] = corner[i] / (corner[i] - corner[j]);
                        sum = add(sum, q, 1.);
                        hits += 1.;
                    }
                }
                let mut p = self.place(
                    x as f32 + sum[0] / hits,
                    y as f32 + sum[1] / hits,
                    z as f32 + sum[2] / hits,
                );
                let list = &self.lists[self.block(x, y, z)];
                // The slope from four samples, then a step onto the surface itself.
                let h = cell * 0.3;
                let mut slope = [0f32; 3];
                let mut mean = 0.;
                for k in [[1., -1., -1.], [-1., -1., 1.], [-1., 1., -1.], [1., 1., 1.]] {
                    let v = self.piece.field(add(p, k, h), list);
                    slope = add(slope, k, v);
                    mean += v * 0.25;
                }
                let steep = len(slope).max(1e-9);
                let normal = slope.map(|v| v / steep);
                let push = (mean / (steep / (4. * h)).max(0.3)).clamp(-cell * 0.5, cell * 0.5);
                p = add(p, normal, -push);
                let c = self.piece.tint(p);
                let v = vertex(p, normal, c, self.piece.kind);
                self.index
                    .insert(self.at(x, y, z) as u32, self.points.len() as u32);
                self.points.push(v);
                self.spots.push(p);
                self.active.push([x, y, z]);
            }
        }
    }
    /// A quad around every edge of the grid that crosses the surface.
    fn join(&self, from: usize, out: &mut Vec<u8>) {
        for &[x, y, z] in self.active.iter().skip(from).take(BATCH) {
            for axis in 0..3 {
                let mut far = [x, y, z];
                far[axis] += 1;
                let a = self.field[self.at(x, y, z)];
                let b = self.field[self.at(far[0], far[1], far[2])];
                let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
                if (a < 0.) == (b < 0.) || [x, y, z][u] == 0 || [x, y, z][v] == 0 {
                    continue;
                }
                let back = |du: usize, dv: usize| {
                    let mut c = [x, y, z];
                    c[u] -= du;
                    c[v] -= dv;
                    self.index.get(&(self.at(c[0], c[1], c[2]) as u32)).copied()
                };
                let (Some(p), Some(q), Some(r), Some(s)) =
                    (back(0, 0), back(1, 0), back(1, 1), back(0, 1))
                else {
                    continue;
                };
                let gap = |a: u32, b: u32| len(sub(self.spots[a as usize], self.spots[b as usize]));
                let order = if gap(p, r) < gap(q, s) {
                    [p, q, r, p, r, s]
                } else {
                    [p, q, s, q, r, s]
                };
                for i in order {
                    out.extend(self.points[i as usize]);
                }
            }
        }
    }
}
/// A part on the workbench. It can be put down after every slice and taken up
/// again in a later frame.
pub(super) struct Work {
    pieces: Vec<Piece>,
    detail: f32,
    casting: Option<Casting>,
    out: Vec<u8>,
}
impl Work {
    /// One more slice. The finished triangles, in the layout of the baked models.
    pub fn step(&mut self) -> Option<Vec<u8>> {
        if self.casting.is_none() {
            let Some(piece) = self.pieces.last_mut() else {
                return Some(std::mem::take(&mut self.out));
            };
            if let Some(mut locks) = piece.locks.take() {
                // Four strands are about a tenth of a millisecond.
                if (0..4).all(|_| locks.grow(piece, &mut self.out)) {
                    piece.locks = Some(locks);
                }
                return None;
            }
            let piece = self.pieces.pop().unwrap();
            self.casting = Casting::new(&piece, self.detail);
        }
        if let Some(c) = &mut self.casting
            && c.step(&mut self.out)
        {
            self.casting = None;
        }
        None
    }
}
/// Where an eye sits, and how big it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Eye(pub Pt, pub f32);
/// All figures, ready to be meshed.
#[derive(Default)]
pub(super) struct Atelier {
    pieces: HashMap<(usize, usize), Vec<Piece>>,
    pub eyes: Vec<Eye>,
}
fn color(word: &str) -> Pt {
    let k = u32::from_str_radix(word, 16).unwrap_or_else(|_| panic!("Not a color: {word}"));
    [16, 8, 0].map(|s| (k >> s & 255) as f32 / 255.)
}
fn material(word: &str) -> u8 {
    match word {
        "paint" => 22,
        "glow" => 2,
        "rubber" => 3,
        "cloth" => 4,
        "metal" => 5,
        "glass" => 6,
        "skin" => 17,
        "hair" => 18,
        "eye" => 19,
        "wet" => 20,
        "cape" => 21,
        other => panic!("Unknown surface {other}"),
    }
}
fn turned(degrees: Pt) -> [Pt; 3] {
    let [p, y, r] = degrees.map(f32::to_radians);
    let q = Pose::HOME.yaw(y).pitch(p).roll(r);
    [q.x, q.y, q.z]
}
/// Halves of a pair lie on both sides of the middle.
fn mirrored(s: Shape) -> Shape {
    let flip = |p: Pt| [p[0], -p[1], p[2]];
    Shape {
        at: flip(s.at),
        form: match s.form {
            Form::Cap(b, r1, r2) => Form::Cap(flip(b), r1, r2),
            f => f,
        },
        // Reflecting twice, around the world and around the shape, is a rotation.
        turn: s.turn.map(|t| {
            let [x, y, z] = t.map(flip);
            [x, y.map(|v| -v), z]
        }),
        ..s
    }
}
impl Atelier {
    pub fn new(src: &str) -> Self {
        let mut out = Self {
            eyes: vec![],
            ..Self::default()
        };
        let mut macros = HashMap::<&str, Vec<&str>>::new();
        let mut words = HashMap::<String, String>::new();
        let mut place = (0, 0);
        let mut open: Option<&str> = None;
        let mut queue: Vec<&str> = src.lines().rev().collect();
        while let Some(line) = queue.pop() {
            let line = line.split('#').next().unwrap().trim();
            let head = line.split_whitespace().next().unwrap_or("");
            if head == "end" {
                open = None;
                continue;
            }
            if let Some(name) = open {
                macros.get_mut(name).unwrap().push(line);
                continue;
            }
            if head == "def" {
                let name = line[3..].trim();
                macros.insert(name, vec![]);
                open = Some(name);
                continue;
            }
            if head == "use" {
                let name = line[3..].trim();
                let body = macros.get(name).unwrap_or_else(|| panic!("No {name}"));
                queue.extend(body.iter().rev());
                continue;
            }
            let args: Vec<String> = line
                .split_whitespace()
                .skip(1)
                .map(|w| match w.strip_prefix('$') {
                    Some(name) => words.get(name).unwrap_or_else(|| panic!("No {w}")).clone(),
                    None => w.to_owned(),
                })
                .collect();
            let nums: Vec<f32> = args.iter().map_while(|w| w.parse().ok()).collect();
            let named = |key: &str| {
                args.iter()
                    .find_map(|w| w.strip_prefix(key)?.strip_prefix('='))
            };
            let value = |key: &str, or: f32| {
                named(key).map_or(or, |v| v.parse().unwrap_or_else(|_| panic!("{line}")))
            };
            let pt3 = |i: usize| -> Pt {
                assert!(nums.len() >= i + 3, "Too short: {line}");
                [nums[i], nums[i + 1], nums[i + 2]]
            };
            let (hero, part) = place;
            match head {
                "" => {}
                "let" => {
                    words.insert(args[0].clone(), args[1].clone());
                }
                "part" => {
                    let part = PARTS.iter().position(|p| *p == args[1]);
                    place = (nums[0] as usize - 1, part.expect("a known part"));
                }
                "shell" | "line" | "&line" | "-line" | "&-line" => {
                    let base = if PARTS[part] == "BROW" { 0 } else { part };
                    let base = out.pieces.get(&(hero, base)).map(|p| p[0].clone());
                    let list = out.pieces.get_mut(&(hero, part));
                    let piece = list.and_then(|p| p.last_mut()).expect("a piece first");
                    if head == "shell" {
                        for mut s in base.expect("something under the shell").shapes {
                            s.grow += if s.op == Op::Add { nums[0] } else { -nums[0] };
                            piece.shapes.push(s);
                        }
                        continue;
                    }
                    let (r1, r2) = (nums[0], nums[1]);
                    let mut path: Vec<Pt> = nums[2..]
                        .chunks_exact(3)
                        .map(|p| [p[0], p[1], p[2]])
                        .collect();
                    // Short steps, so that it follows the skin.
                    let on = named("on").map(|_| value("on", 0.));
                    let step = if on.is_some() { 0.022 } else { 1e3 };
                    let mut fine = vec![path[0]];
                    for i in 1..path.len() {
                        let (b, c) = (path[i - 1], path[i]);
                        // A curve through all the points.
                        let round = path.first() == path.last() && path.len() > 3;
                        let a = match i {
                            1 if round => path[path.len() - 2],
                            1 => b,
                            _ => path[i - 2],
                        };
                        let d = match path.get(i + 1) {
                            Some(d) => *d,
                            None if round => path[1],
                            None => c,
                        };
                        let bends = if path.len() > 2 { 4. } else { 1. };
                        let n = (len(sub(c, b)) / step).ceil().max(bends);
                        for j in 1..=n as usize {
                            let t = j as f32 / n;
                            fine.push(std::array::from_fn(|k| {
                                let (a, b, c, d) = (a[k], b[k], c[k], d[k]);
                                b + 0.5
                                    * t
                                    * (c - a
                                        + t * (2. * a - 5. * b + 4. * c - d
                                            + t * (3. * (b - c) + d - a)))
                            }));
                        }
                    }
                    path = fine;
                    if let (Some(on), Some(base)) = (on, &base) {
                        for p in &mut path {
                            p[0] = base.front(p[1], p[2]) + on;
                        }
                    }
                    let op = if head.contains('-') { Op::Cut } else { Op::Add };
                    let last = path.len() as f32 - 1.;
                    let thick = |i: usize| {
                        let u = i as f32 / last;
                        // "fat" swells the middle.
                        r1 + (r2 - r1) * u + value("fat", 0.) * 4. * u * (1. - u)
                    };
                    for (i, w) in path.windows(2).enumerate() {
                        let s =
                            Shape::cap(w[0], w[1], thick(i), thick(i + 1), op, value("k", 0.004));
                        piece.shapes.push(s);
                        if head.starts_with('&') {
                            piece.shapes.push(mirrored(s));
                        }
                    }
                }
                "eye" => {
                    out.eyes
                        .resize(out.eyes.len().max(hero + 1), Eye::default());
                    out.eyes[hero] = Eye(pt3(0), nums[3]);
                }
                "piece" => {
                    let team = args[1] == "team";
                    out.pieces.entry(place).or_default().push(Piece {
                        color: if team { [1.; 3] } else { color(&args[1]) },
                        kind: material(&args[0]) | if team { 0x80 } else { 0 },
                        cell: value("cell", 0.02),
                        fine: args.iter().any(|w| w == "fine"),
                        shapes: vec![],
                        combs: vec![],
                        dabs: vec![],
                        locks: None,
                    });
                }
                _ => {
                    let base = if PARTS[part] == "BROW" { 0 } else { part };
                    let base = out.pieces.get(&(hero, base)).map(|p| p[0].clone());
                    let list = out.pieces.get_mut(&(hero, part)).expect("a piece first");
                    if head == "locks" {
                        let (piece, under) = list.split_last_mut().unwrap();
                        let under = under.iter().rfind(|p| p.locks.is_none());
                        let under = under.expect("something to grow on");
                        let mut flow = named("flow").unwrap_or("0,0,-1").split(',');
                        piece.locks = Some(Locks {
                            under: Box::new(under.clone()),
                            skin: base.map(Box::new),
                            from: pt3(0),
                            count: nums[3] as usize,
                            long: nums[4],
                            thick: (nums[5], nums[6]),
                            flow: std::array::from_fn(|_| flow.next().unwrap().parse().unwrap()),
                            crown: value("crown", 0.),
                            wild: value("wild", 0.3),
                            lift: value("lift", 0.),
                            wave: value("wave", 0.),
                            seed: value("seed", 1.) as u32 * 7919 + 17,
                            grown: 0,
                        });
                        continue;
                    }
                    let piece = list.last_mut().unwrap();
                    let both = head.starts_with('&');
                    let head = head.trim_start_matches('&');
                    match head {
                        "comb" => piece.combs.push(Comb(pt3(0), nums[3], nums[4])),
                        "dab" => {
                            for s in if both { vec![1., -1.] } else { vec![1.] } {
                                let [x, y, z] = pt3(0);
                                piece.dabs.push(Dab {
                                    at: [x, y * s, z],
                                    r: nums[3],
                                    color: color(&args[4]),
                                    much: args[5].parse().unwrap(),
                                });
                            }
                        }
                        "mop" => mop(piece, &nums, &value),
                        _ => {
                            let (op, form) = match head.as_bytes()[0] {
                                b'-' => (Op::Cut, &head[1..]),
                                b'*' => (Op::Keep, &head[1..]),
                                _ => (Op::Add, head),
                            };
                            let form = match form {
                                "ball" if nums.len() == 4 => Form::Ball([nums[3]; 3]),
                                "ball" => Form::Ball(pt3(3)),
                                "cap" => Form::Cap(
                                    sub(pt3(3), pt3(0)),
                                    nums[6],
                                    *nums.get(7).unwrap_or(&nums[6]),
                                ),
                                "box" => Form::Slab(pt3(3), value("r", 0.02)),
                                "ring" => Form::Ring(nums[3], nums[4]),
                                other => panic!("Unknown shape {other}"),
                            };
                            let shape = Shape {
                                form,
                                at: pt3(0),
                                turn: named("rot").map(|r| {
                                    let mut it = r.split(',').map(|v| v.parse().unwrap());
                                    turned(std::array::from_fn(|_| it.next().unwrap_or(0.)))
                                }),
                                op,
                                soft: value("k", 0.02),
                                grow: 0.,
                            };
                            let mut shape = shape;
                            if named("on").is_some() {
                                let base = base.as_ref().expect("something to put it on");
                                shape.at[0] =
                                    base.front(shape.at[1], shape.at[2]) + value("on", 0.);
                            }
                            piece.shapes.push(shape);
                            if both {
                                piece.shapes.push(mirrored(shape));
                            }
                        }
                    }
                }
            }
        }
        out
    }
    /// Starts on one part.
    pub fn begin(&self, hero: usize, part: usize, detail: f32) -> Work {
        let all = self.pieces.get(&(hero, part)).into_iter().flatten();
        let mut pieces: Vec<_> = all.filter(|p| !p.fine || detail > 1.).cloned().collect();
        pieces.reverse();
        Work {
            pieces,
            detail,
            casting: None,
            out: vec![],
        }
    }
    /// The whole part at once.
    #[cfg(test)]
    pub fn part(&self, hero: usize, part: usize, detail: f32) -> Vec<u8> {
        let mut work = self.begin(hero, part, detail);
        loop {
            if let Some(mesh) = work.step() {
                return mesh;
            }
        }
    }
}
/// Strands that lie on the piece before this one and follow its shape. They run along
/// "flow" and, by "crown", away from a point inside. There can be a thousand of them, so
/// they only grow once somebody looks, a few at a time.
#[derive(Clone, Debug)]
struct Locks {
    under: Box<Piece>,
    skin: Option<Box<Piece>>,
    from: Pt,
    count: usize,
    long: f32,
    /// Thickness at the root and at the tip.
    thick: (f32, f32),
    flow: Pt,
    crown: f32,
    wild: f32,
    lift: f32,
    wave: f32,
    seed: u32,
    grown: usize,
}
fn nearby(p: &Piece, at: Pt, r: f32) -> Vec<u16> {
    (0..p.shapes.len() as u16)
        .filter(|&i| {
            let s = &p.shapes[i as usize];
            s.op != Op::Add || s.far(at) < r + s.soft
        })
        .collect()
}
impl Locks {
    fn roll(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 8388608. - 1.
    }
    /// Adds one more strand, a thin tube. False when all have grown.
    fn grow(&mut self, piece: &Piece, out: &mut Vec<u8>) -> bool {
        const STEPS: usize = 8;
        const SIDES: usize = 4;
        if self.grown == self.count {
            return false;
        }
        let i = self.grown as f32;
        self.grown += 1;
        let z = 1. - (i + 0.5) / self.count as f32 * 2.;
        let a = i * 2.399_963 + self.roll() * 0.2;
        let flat = (1. - z * z).sqrt();
        let d = [a.cos() * flat, a.sin() * flat, z];
        let jitter = [self.roll(), self.roll(), self.roll()];
        let under = &self.under;
        // From far outside towards the point, until it meets the hair.
        let all: Vec<u16> = (0..under.shapes.len() as u16).collect();
        let mut far = 0.6;
        while far > 0. {
            let gap = under.field(add(self.from, d, far), &all);
            if gap < 0.001 {
                break;
            }
            far -= gap.max(0.002) * 0.8;
        }
        let mut at = add(self.from, d, far);
        let buried = |s: &Piece| s.field(at, &nearby(s, at, 0.05)) < -0.002;
        if far <= 0. || self.skin.as_ref().is_some_and(|s| buried(s)) {
            return true;
        }
        let size = self.long * (1. + 0.35 * jitter[0]);
        let root = self.thick.0 * (1. + 0.3 * jitter[1]);
        let phase = jitter[2] * 9.;
        let list = nearby(under, at, size + 0.03);
        let slope = |p: Pt| {
            let d = under.field(p, &list);
            let g: Pt = std::array::from_fn(|i| {
                let mut q = p;
                q[i] += 0.004;
                under.field(q, &list) - d
            });
            (d, g.map(|v| v / len(g).max(1e-9)))
        };
        let mut up = slope(at).1;
        // No two strands have quite the same color.
        let shade = 1. + 0.22 * jitter[1];
        let mut last: Option<[[u8; VERTEX]; SIDES]> = None;
        for j in 0..STEPS {
            let u = (j + 1) as f32 / STEPS as f32;
            let away = add(self.flow, sub(at, self.from), self.crown);
            let mut way = add(away, jitter, self.wild);
            way = add(way, up, -dot(way, up));
            way = way.map(|v| v / len(way).max(1e-3));
            let side = [
                up[1] * way[2] - up[2] * way[1],
                up[2] * way[0] - up[0] * way[2],
                up[0] * way[1] - up[1] * way[0],
            ];
            let mut to = add(at, way, size / STEPS as f32);
            to = add(to, side, self.wave * (phase + u * 7.).sin());
            // Half sunk into the hair below, and free at the tip.
            let gap;
            (gap, up) = slope(to);
            to = add(to, up, self.lift * u * u - 0.35 * root - gap);
            let r = (root * (0.35 + 2.2 * u).min(1.)).min(root + (self.thick.1 - root) * u * u);
            let c = piece.tint(to).map(|c| c * shade);
            let ring = std::array::from_fn(|k| {
                let (sin, cos) = (k as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
                let n = add(up.map(|v| v * cos), side, sin);
                vertex(add(to, n, r), n, c, piece.kind)
            });
            if let Some(last) = last {
                for k in 0..SIDES {
                    let l = (k + 1) % SIDES;
                    for v in [last[k], ring[k], ring[l], last[k], ring[l], last[l]] {
                        out.extend(v);
                    }
                }
            }
            last = Some(ring);
            at = to;
        }
        true
    }
}
/// Locks of hair all around an ellipsoid: center, radii, how many, how long, then
/// the thickness at the root and at the tip.
fn mop(piece: &mut Piece, n: &[f32], value: &dyn Fn(&str, f32) -> f32) {
    let (c, r) = ([n[0], n[1], n[2]], [n[3], n[4], n[5]]);
    let (count, long, root, tip) = (n[6] as usize, n[7], n[8], n[9]);
    let (droop, swirl, wild) = (value("droop", 0.5), value("swirl", 0.), value("wild", 0.3));
    let (floor, front, soft) = (value("floor", -1.), value("front", 2.), value("k", 0.02));
    let back = value("back", 0.);
    let mut seed = value("seed", 1.) as u32 * 7919 + 17;
    let mut roll = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 8388608. - 1.
    };
    for i in 0..count {
        let z = 1. - (i as f32 + 0.5) / count as f32 * 2.;
        let a = i as f32 * 2.399_963;
        let flat = (1. - z * z).sqrt();
        let d = [a.cos() * flat, a.sin() * flat, z];
        let jitter = [roll(), roll(), roll()];
        if z < floor || d[0] > front && z < 0.75 {
            continue;
        }
        let from: Pt = std::array::from_fn(|i| c[i] + d[i] * r[i]);
        let side = [-d[1], d[0], 0.];
        let mut way = add(d, side, swirl);
        way = add(way, jitter, wild);
        way[2] -= droop * flat;
        way[0] -= back;
        let to = way.map(|v| v / len(way).max(1e-3) * long * (1. + 0.35 * jitter[1]));
        // Every lock leaves the head, turns and falls.
        let size = len(to);
        let mut at = from;
        let mut dir = d.map(|v| v * 0.6);
        const STEPS: usize = 4;
        for j in 0..STEPS {
            let u = (j + 1) as f32 / STEPS as f32;
            dir = add(dir, to, 0.55 / size);
            dir[2] -= droop * u * 0.8;
            let l = len(dir).max(1e-3);
            dir = dir.map(|v| v / l);
            let next = add(at, dir, size / STEPS as f32);
            let thick = |u: f32| root + (tip - root) * u * u;
            piece.shapes.push(Shape::cap(
                at,
                next,
                thick(u - 1. / STEPS as f32),
                thick(u),
                Op::Add,
                soft,
            ));
            at = next;
        }
    }
}
#[test]
fn clay_closes_around_a_ball_and_mirrors() {
    let a = Atelier::new(
        "part 1 HEAD\npiece skin ff8000 cell=.05\n&ball .1 .5 0 .2 .1 .3 rot=20,30,10\n-ball .1 .5 .3 .1",
    );
    let v = a.part(0, 0, 1.);
    assert!(v.len() / VERTEX > 300 && v.len() % (VERTEX * 3) == 0);
    let points: Vec<Pt> = v
        .chunks_exact(VERTEX)
        .map(|b| {
            std::array::from_fn(|i| f32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap()))
        })
        .collect();
    // Every edge belongs to exactly two triangles, so there are no holes.
    let key = |p: Pt| p.map(|x| (x * 1e5).round() as i32);
    let mut edges = HashMap::new();
    for t in points.chunks_exact(3) {
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let (a, b) = (key(t[a]), key(t[b]));
            *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
        }
    }
    assert!(edges.values().all(|n| n % 2 == 0));
    let low = points.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
    let high = points.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
    assert!((low + high).abs() < 0.02, "{low} {high}");
}
