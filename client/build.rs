// Bake Sculta's Z-up scene exports into one packed, smooth-shaded vertex buffer.
// Only asset authors need the Sculta binary.
use std::{collections::BTreeMap, env, fmt::Write, fs, path::PathBuf};
type Point = [f32; 3];
/// Position, normal, then sRGB color with the surface kind in the last byte.
type Vertex = (Point, Point, [u8; 4]);

fn cross(a: Point, b: Point, c: Point) -> Point {
    let [x, y, z] = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let [u, v, w] = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    [y * w - z * v, z * u - x * w, x * v - y * u]
}
fn dot(a: Point, b: Point) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}
fn unit(n: Point) -> Point {
    let l = dot(n, n).sqrt();
    assert!(l > 0.);
    n.map(|x| x / l)
}
/// Color and surface. Surface numbers match the constants in scene.glsl.
fn paint(name: &str) -> (u32, u8) {
    const ACCENT: u8 = 0x80;
    match name {
        "Team" => (0xffffff, 1 | ACCENT),
        "Glow" => (0xffffff, 2 | ACCENT),
        "Ink" => (0x1d242c, 3),
        "Rubber" => (0x14171b, 3),
        "Cloth" => (0x59616a, 4 | ACCENT),
        "Strap" => (0x6f6047, 4),
        "Slate" => (0x3a5168, 1),
        "Steel" => (0x6b747d, 5),
        "Metal" => (0xa9b8c6, 5),
        "Gold" => (0xe2a03a, 5),
        "Ice" => (0xe8f2f4, 1),
        "Red" => (0xe23a28, 1),
        "Olive" => (0x66733f, 1),
        "Green" => (0x059e66, 1),
        "Visor" => (0x0d1c28, 6),
        "Sun" => (0xffe2a0, 2),
        "Mint" => (0x5fffe4, 2),
        "Tail" => (0xff2a1c, 2),
        "Wood" => (0x9a5a30, 7),
        "Bark" => (0x5d4430, 7),
        "Leaf" => (0x4f8a3c, 8),
        "Lime" => (0x7fae45, 8),
        "Pine" => (0x2f6a3a, 8),
        other => panic!("Unknown palette entry {other}"),
    }
}
/// Blend the normals of faces that meet at under 50 degrees, weighted by area, so
/// large panels stay flat and their bevels catch the light.
fn smooth(faces: &[[Point; 3]], color: [u8; 4], out: &mut Vec<Vertex>) {
    let key = |p: Point| p.map(|x| (x * 8192.).round() as i32);
    let mut shared = BTreeMap::<[i32; 3], Vec<Point>>::new();
    for f in faces {
        let n = cross(f[0], f[1], f[2]);
        for &p in f {
            shared.entry(key(p)).or_default().push(n);
        }
    }
    for f in faces {
        let own = unit(cross(f[0], f[1], f[2]));
        for &p in f {
            let mut sum = [0.; 3];
            for &n in &shared[&key(p)] {
                if dot(unit(n), own) > 0.64 {
                    sum = std::array::from_fn(|i| sum[i] + n[i]);
                }
            }
            out.push((p, unit(sum), color));
        }
    }
}
#[path = "assets/move_parts.rs"]
mod move_parts;
#[path = "assets/plants.rs"]
mod plants;
#[path = "assets/stage_parts.rs"]
mod stage_parts;
fn main() {
    println!("cargo:rerun-if-changed=assets/move_parts.rs");
    let mut groups = BTreeMap::<String, Vec<Vertex>>::new();
    for name in ["operator", "weapons", "gear", "props"] {
        let file = format!("assets/{name}.obj");
        println!("cargo:rerun-if-changed={file}");
        let src = fs::read_to_string(file).unwrap();
        let mut vertices = Vec::<Point>::new();
        // Each part smooths on its own.
        let mut parts = Vec::<(String, [u8; 4], Vec<[Point; 3]>)>::new();
        for line in src.lines() {
            let mut it = line.split_whitespace();
            match it.next() {
                Some("o") => {
                    let mut words = it.next().unwrap().split('_');
                    let group = words.next().unwrap().to_owned();
                    let (rgb, surface) = paint(words.next().unwrap());
                    let [_, r, g, b] = rgb.to_be_bytes();
                    parts.push((group, [r, g, b, surface], vec![]));
                }
                Some("v") => {
                    vertices.push(std::array::from_fn(|_| it.next().unwrap().parse().unwrap()))
                }
                Some("f") => {
                    let points: Vec<_> = it
                        .map(|s| vertices[s.parse::<usize>().unwrap() - 1])
                        .collect();
                    let faces = &mut parts.last_mut().unwrap().2;
                    for t in points[1..].windows(2) {
                        let face = [points[0], t[0], t[1]];
                        let n = cross(face[0], face[1], face[2]);
                        if dot(n, n) > 1e-14 {
                            faces.push(face);
                        }
                    }
                }
                _ => {}
            }
        }
        for (group, color, faces) in parts {
            smooth(&faces, color, groups.entry(group).or_default());
        }
    }
    println!("cargo:rerun-if-changed=assets/stage_parts.rs");
    stage_parts::bake(&mut groups);
    println!("cargo:rerun-if-changed=assets/plants.rs");
    plants::bake(&mut groups);
    move_parts::bake(&mut groups);
    let mut names = String::from(
        "#[allow(clippy::upper_case_acronyms)]\n#[derive(Clone, Copy, PartialEq, Eq, Debug)]\npub enum Model {",
    );
    let mut ranges = String::new();
    let mut data = Vec::<u8>::new();
    let mut first = 0;
    let count = groups.len();
    for (name, body) in groups {
        write!(names, "{name},").unwrap();
        write!(ranges, "({first},{}),", body.len()).unwrap();
        first += body.len();
        for (p, n, color) in body {
            for x in p {
                data.extend(x.to_le_bytes());
            }
            for x in n {
                data.push((x * 127.).round() as i8 as u8);
            }
            data.push(0);
            data.extend(color);
        }
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("models.bin"), data).unwrap();
    fs::write(
        out.join("models.rs"),
        format!("{names}}}\npub const MODELS: usize = {count};\nconst RANGES: [(i32, i32); MODELS] = [{ranges}];\n"),
    )
    .unwrap();
}
