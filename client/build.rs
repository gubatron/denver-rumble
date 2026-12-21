// Bake the convex faces of Sculta's Z-up scene exports into read-only WASM data.
// Only asset authors need the Sculta binary.
use std::{collections::BTreeMap, env, fmt::Write, fs, path::PathBuf};
type Point = [f32; 3];
fn normal(a: Point, b: Point, c: Point) -> Point {
    let [x, y, z] = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let [u, v, w] = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [y * w - z * v, z * u - x * w, x * v - y * u];
    let l = n.iter().map(|x| x * x).sum::<f32>().sqrt();
    assert!(l > 0.);
    n.map(|x| x / l)
}
fn main() {
    let mut groups = BTreeMap::<String, String>::new();
    for name in ["operator", "weapons", "gear", "park"] {
        let file = format!("assets/{name}.obj");
        println!("cargo:rerun-if-changed={file}");
        let mut vertices = Vec::<Point>::new();
        let src = fs::read_to_string(file).unwrap();
        let mut group = "";
        let mut paint = 0;
        for line in src.lines() {
            let mut it = line.split_whitespace();
            match it.next() {
                Some("o") => {
                    let mut parts = it.next().unwrap().split('_');
                    group = parts.next().unwrap();
                    paint = match parts.next().unwrap() {
                        "Team" => 0,
                        "Ink" => 0x121e30,
                        "Slate" => 0x3a5168,
                        "Metal" => 0x93aabe,
                        "Ice" => 0xe8fafc,
                        "Gold" => 0xffae29,
                        "Sun" => 0xffec98,
                        "Mint" => 0x65ffea,
                        "Red" => 0xff4532,
                        "Olive" => 0x869948,
                        "Wood" => 0xd46230,
                        "Bark" => 0x61422b,
                        "Leaf" => 0x438948,
                        "Lime" => 0x81b747,
                        "Pine" => 0x20674a,
                        "Green" => 0x059e66,
                        other => panic!("Unknown palette entry {other}"),
                    }
                }
                Some("v") => {
                    vertices.push(std::array::from_fn(|_| it.next().unwrap().parse().unwrap()))
                }
                Some("f") => {
                    let points: Vec<_> = it
                        .map(|s| vertices[s.parse::<usize>().unwrap() - 1])
                        .collect();
                    for t in points[1..].windows(2) {
                        let p = [points[0], t[0], t[1]];
                        let n = normal(p[0], p[1], p[2]);
                        writeln!(
                            groups.entry(group.into()).or_default(),
                            "Facet({p:?},{n:?},{paint}),"
                        )
                        .unwrap();
                    }
                }
                _ => {}
            }
        }
    }
    let mut out = String::new();
    for (name, body) in groups {
        writeln!(out, "static {name}: &[Facet] = &[{body}];").unwrap();
    }
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("models.rs"),
        out,
    )
    .unwrap()
}
