// The places everybody on Colfax knows. Each one is drawn from the middle of its front
// wall at `q`, facing `f`, and `w` wide.
use super::colfax::*;
use super::*;
use crate::render::denver::painted;
use crate::render::light::light;

const PINKISH: u32 = 0xd985b4;
const TILE: u32 = 0xa8452e;
const JADE: u32 = 0x2f6a5c;
const BONE: u32 = 0xe4dccb;
const NIGHT: u32 = 0x1d1a24;
const COCOA: u32 = 0x4a2c1c;

/// Flat disc on a wall, `r` around and `d` thick.
fn disc(m: &mut Mesh, q: V, f: V, [x, y, z]: Pt, r: f32, d: f32, k: u32) {
    let c = |z| pt(on(q, f, x, z), y);
    // `bar` narrows round things along the ground, so widen this one again.
    let n = 18;
    let rim = |i: usize, z: f32| {
        let v = V(r, 0.).rot(i as f32 * std::f32::consts::TAU / n as f32);
        pt(on(q, f, x + v.0 * SLIM, z), y + v.1)
    };
    for i in 0..n {
        m.tri(c(z + d), rim(i, z + d), rim(i + 1, z + d), k, 1.);
        m.quad(
            [rim(i, z), rim(i + 1, z), rim(i + 1, z + d), rim(i, z + d)],
            k,
            0.8,
        );
    }
}
/// Doughnut seen from the front, with sprinkles.
fn doughnut(m: &mut Mesh, q: V, f: V, [x, y, z]: Pt, r: f32, icing: u32, hole: u32) {
    disc(m, q, f, [x, y, z], r, 0.06, 0xc98a4a);
    disc(m, q, f, [x, y, z + 0.05], r * 0.88, 0.05, icing);
    disc(m, q, f, [x, y, z + 0.1], r * 0.3, 0.02, hole);
    for i in 0..9 {
        let v = V(r * 0.6, 0.).rot(i as f32 * 0.7);
        let k = [0xffe08a, 0x7fd4e8, 0xf4f0e4][i % 3];
        let at = [x + v.0 * SLIM, y + v.1, z + 0.12];
        part(m, q, f, at, [r * 0.16, r * 0.07, 0.02], k);
    }
}
/// Tiled hip roof over a box `w` by `d`, rising `h` above `y`.
fn hip(m: &mut Mesh, q: V, f: V, [x, y, z]: Pt, w: f32, d: f32, h: f32, k: u32) {
    let (a, b) = (w / 2., d / 2.);
    let c = [(-a, b), (a, b), (a, -b), (-a, -b)];
    let p = |(dx, dz): (f32, f32), y: f32| pt(on(q, f, x + dx, z + dz), y);
    let top = p((0., 0.), y + h);
    for i in 0..4 {
        let (l, r) = (c[i], c[(i + 1) % 4]);
        m.tri(p(l, y), p(r, y), top, k, 1.);
        // Rows of tiles running up to the ridge.
        for j in 1..9 {
            let u = j as f32 / 9.;
            let foot = (l.0 + (r.0 - l.0) * u, l.1 + (r.1 - l.1) * u);
            let reach = 1. - (u - 0.5).abs() * 2.;
            let head = (foot.0 * (1. - reach), foot.1 * (1. - reach));
            bar(m, p(foot, y), p(head, y + h * reach), 0.06, 0.05, k, 4);
        }
        bar(m, p(l, y), top, 0.09, 0.07, 0x8a3626, 5);
    }
    part(m, q, f, [x, y - 0.12, z], [w + 0.1, 0.24, d + 0.1], JADE);
}
/// White letter board with changeable black letters.
fn board(m: &mut Mesh, q: V, f: V, [x, y, z]: Pt, w: f32, h: f32, lines: &[&str]) {
    part(m, q, f, [x, y, z], [w + 0.3, h + 0.3, 0.24], JADE);
    m.glow(|m| part(m, q, f, [x, y, z + 0.13], [w, h, 0.04], 0xcfcab8));
    let step = h / lines.len() as f32;
    for (i, line) in lines.iter().enumerate() {
        let y = y + h / 2. - step * (i as f32 + 0.5);
        part(m, q, f, [x, y - step / 2., z + 0.16], [w, 0.03, 0.02], INK);
        ink(m, q, f, [x, y, z + 0.17], line, step * 0.066, INK);
    }
}
/// Painted letters, which do not shine.
fn ink(m: &mut Mesh, q: V, f: V, [x, y, z]: Pt, text: &str, size: f32, k: u32) {
    let at = pt(on(q, f, x, z), y);
    painted(m, at, [f.0, 0., f.1], [0., -1., 0.], text, size, k);
}
/// Tall panes in dark frames from `a` to `b` along a wall.
fn panes(m: &mut Mesh, q: V, f: V, (a, b): (f32, f32), n: usize, frame: u32, lit: u32) {
    let w = (b - a) / n as f32;
    for i in 0..n {
        let x = a + w * (i as f32 + 0.5);
        part(m, q, f, [x, 0.35, 0.05], [w, 0.7, 0.16], frame);
        m.glow(|m| part(m, q, f, [x, 1.65, 0.02], [w - 0.14, 1.8, 0.06], lit));
        part(m, q, f, [x - w / 2., 1.4, 0.08], [0.12, 2.6, 0.16], frame);
    }
    part(m, q, f, [b, 1.4, 0.08], [0.12, 2.6, 0.16], frame);
    part(
        m,
        q,
        f,
        [(a + b) / 2., 2.66, 0.08],
        [b - a, 0.2, 0.2],
        frame,
    );
}
fn door(m: &mut Mesh, q: V, f: V, x: f32, k: u32) {
    part(m, q, f, [x, 1.2, 0.06], [1.15, 2.4, 0.14], k);
    m.glow(|m| part(m, q, f, [x, 1.45, 0.14], [0.75, 1.5, 0.04], LIT));
    part(m, q, f, [x + 0.42, 1.1, 0.18], [0.06, 0.5, 0.06], STEEL);
    part(m, q, f, [x, 0.03, 0.6], [1.2, 0.05, 0.9], 0x4a3438);
}

/// The Ogden, from 1919: tan brick, two corner towers under red tiles, a frieze of
/// glazed diamonds, and a letter board as wide as everything between the towers.
pub(super) fn ogden(m: &mut Mesh, q: V, w: f32, d: f32) {
    let wall = 0xbda384;
    shell(m, q, E, [w - 0.4, 6.7, d], wall, BONE);
    let tower = w * 0.29;
    for s in [-1., 1.] {
        let x = s * (w - tower) / 2.;
        part(m, q, E, [x, 3.8, -1.1], [tower, 7.6, 3.4], wall);
        // Chamfered corners, a stone base and a stone window stack.
        part(m, q, E, [x, 0.6, -1.05], [tower + 0.2, 1.2, 3.6], BONE);
        part(m, q, E, [x, 1.35, -1.05], [tower + 0.1, 0.16, 3.5], BONE);
        window(m, q + V(0., 0.6), E, x, 5.05, 0.95, 1.4, BONE);
        part(m, q, E, [x, 6.05, 0.66], [1.5, 0.2, 0.3], BONE);
        m.tri(
            pt(on(q, E, x - 0.8, 0.8), 6.14),
            pt(on(q, E, x + 0.8, 0.8), 6.14),
            pt(on(q, E, x, 0.8), 6.5),
            BONE,
            1.,
        );
        part(m, q, E, [x, 2.7, 0.64], [1.5, 2.2, 0.16], BONE);
        part(m, q, E, [x, 2.75, 0.74], [0.95, 1.7, 0.06], 0x2c2650);
        // Glazed frieze under the eaves.
        part(m, q, E, [x, 7.05, 0.64], [tower - 0.3, 0.62, 0.1], 0x2c5f78);
        for i in 0..7 {
            let at = [x + (i as f32 - 3.) * tower * 0.12, 7.05, 0.71];
            let k = if i % 2 == 0 { 0x7fb8a0 } else { 0xb8a058 };
            part(m, q, E, at, [0.17, 0.36, 0.04], k);
        }
        hip(m, q, E, [x, 7.75, -1.1], tower + 1., 4.4, 1.5, TILE);
        for i in 0..6 {
            let at = [x + (i as f32 - 2.5) * tower * 0.18, 7.45, 0.85];
            part(m, q, E, at, [0.1, 0.16, 0.5], JADE);
        }
    }
    let mid = w - 2. * tower;
    // Tiles and frieze between the towers.
    part(m, q, E, [0., 6.5, 0.04], [mid, 0.7, 0.1], 0x2c5f78);
    for i in 0..(mid / 0.4) as usize {
        let x = i as f32 * 0.4 - mid / 2. + 0.25;
        let k = [0x7fb8a0, 0xb8a058][i % 2];
        part(m, q, E, [x, 6.5, 0.1], [0.17, 0.4, 0.04], k);
        let c = |z, y| pt(on(q, E, x, z), y);
        bar(m, c(-0.9, 7.75), c(0.55, 7.05), 0.25, 0.25, TILE, 6);
    }
    // The letter board. Half of the bands are late, the rest are neighbors.
    let (bw, bh) = (mid + 0.9, 3.);
    let z = 0.85;
    part(m, q, E, [0., 4.6, z - 0.45], [bw - 0.2, bh, 0.7], JADE);
    part(m, q, E, [0., 5.66, z], [bw + 0.3, 1.1, 0.24], JADE);
    m.glow(|m| part(m, q, E, [0., 5.66, z + 0.13], [bw, 0.9, 0.04], 0xe8dcc0));
    let size = bw / 84.;
    ink(
        m,
        q,
        E,
        [0., 5.66, z + 0.17],
        "OGDEN THEATRE",
        size,
        0x8c1c1c,
    );
    board(
        m,
        q,
        E,
        [0., 4.02, z],
        bw,
        1.95,
        &["12-31 DJ MARKS", "THE BAND IS LATE", "NO REFUNDS"],
    );
    // A row of white doors with posters, and bicycle hoops.
    part(m, q, E, [0., 1.45, 0.04], [mid - 0.2, 2.9, 0.1], 0xd8d2c4);
    let n = 6;
    for i in 0..n {
        let x = (i as f32 + 0.5) * (mid - 0.6) / n as f32 - (mid - 0.6) / 2.;
        let dw = (mid - 0.6) / n as f32;
        m.glow(|m| part(m, q, E, [x, 1.55, 0.1], [dw - 0.16, 1.5, 0.05], 0xb8884c));
        let k = [0xa8302c, 0x2c5f78, 0xb8a058, 0x5c3c70][i % 4];
        part(m, q, E, [x, 1.7, 0.14], [dw * 0.5, 0.8, 0.03], k);
        part(m, q, E, [x, 0.4, 0.1], [dw - 0.1, 0.7, 0.06], BONE);
    }
    for x in [-mid * 0.45, mid * 0.45] {
        prop(m, pt(on(q, E, x, 1.), 0.), |m| {
            let c = |dx: f32, y: f32| pt(on(q, E, x + dx, 1.), y);
            for (a, b) in [
                (c(-0.25, 0.), c(-0.25, 0.7)),
                (c(-0.25, 0.7), c(0.25, 0.7)),
                (c(0.25, 0.7), c(0.25, 0.)),
            ] {
                bar(m, a, b, 0.035, 0.035, STEEL, 5);
            }
        });
    }
}

/// The Fillmore: a brick hall from 1907 under a bowed roof, once a roller rink.
pub(super) fn fillmore(m: &mut Mesh, q: V, w: f32, d: f32) {
    let wall = 0x975645;
    shell(m, q, E, [w, 5.4, d], wall, BONE);
    let r = w * 0.46;
    let arc = |i: usize| V(r, 0.).rot(i as f32 * std::f32::consts::PI / 18.);
    for i in 0..18 {
        let (u, v) = (arc(i), arc(i + 1));
        let p = |v: V, z: f32| pt(on(q, E, v.0, z), 5.5 + v.1 * 0.4);
        m.quad(
            [p(u, -0.6), p(v, -0.6), p(v, 0.6 - d), p(u, 0.6 - d)],
            0x5a5660,
            1.,
        );
        // The gable in brick, edged in stone.
        m.tri(
            pt(on(q, E, 0., 0.02), 5.4),
            p(u, 0.02),
            p(v, 0.02),
            wall,
            1.,
        );
        m.quad([p(u, 0.02), p(u, -0.6), p(v, -0.6), p(v, 0.02)], BONE, 1.);
        bar(m, p(u, 0.05), p(v, 0.05), 0.14, 0.14, BONE, 5);
    }
    for i in 1..(d / 2.2) as usize {
        for j in 0..18 {
            let z = -0.6 - i as f32 * 2.2;
            let p = |v: V| pt(on(q, E, v.0, z), 5.53 + v.1 * 0.4);
            bar(m, p(arc(j)), p(arc(j + 1)), 0.05, 0.05, 0x3c3944, 4);
        }
    }
    // Round window in the gable, arched ones along the wall.
    disc(m, q, E, [0., 6.75, 0.04], 0.85, 0.08, BONE);
    m.glow(|m| disc(m, q, E, [0., 6.75, 0.12], 0.66, 0.03, 0xb878d0));
    part(m, q, E, [0., 6.75, 0.17], [1.1, 0.07, 0.04], BONE);
    part(m, q, E, [0., 6.75, 0.17], [0.07, 1.3, 0.04], BONE);
    for i in 0..6 {
        let x = (i as f32 - 2.5) * w / 6.3;
        part(
            m,
            q,
            E,
            [x + w / 12.6, 2.7, 0.1],
            [0.4, 5.2, 0.24],
            0x8a4c3c,
        );
        if i == 2 || i == 3 {
            continue;
        }
        m.glow(|m| part(m, q, E, [x, 4.05, 0.03], [1.1, 1.2, 0.06], 0x9a68b8));
        disc(m, q, E, [x, 4.65, 0.], 0.66, 0.06, BONE);
        m.glow(|m| disc(m, q, E, [x, 4.6, 0.05], 0.54, 0.03, 0x9a68b8));
        for dx in [-0.56, 0., 0.56] {
            part(m, q, E, [x + dx, 4.1, 0.09], [0.08, 1.4, 0.06], BONE);
        }
        // Posters below.
        let k = [0xc8683c, 0x3c7a8a, 0, 0, 0x8a3c70, 0xb8a048][i];
        part(m, q, E, [x, 1.7, 0.08], [1.3, 1.9, 0.1], INK);
        part(m, q, E, [x, 1.7, 0.14], [1.1, 1.7, 0.03], k);
        disc(m, q, E, [x, 1.95, 0.16], 0.34, 0.02, CREAM);
        part(m, q, E, [x, 1.15, 0.17], [0.8, 0.14, 0.02], CREAM);
    }
    // Doors under a deep canopy, with the chandeliers glowing inside.
    let c = w * 0.34;
    part(m, q, E, [0., 1.4, 0.05], [c, 2.8, 0.12], 0x2b2434);
    for i in 0..4 {
        let x = (i as f32 - 1.5) * c / 4.2;
        m.glow(|m| part(m, q, E, [x, 1.4, 0.13], [c / 5.4, 2.1, 0.05], 0xd890e0));
        part(m, q, E, [x + c / 12., 1.2, 0.2], [0.06, 0.6, 0.05], STEEL);
    }
    let k = w * 0.72;
    part(m, q, E, [0., 4.15, 1.], [k, 2.3, 2.], 0x35204c);
    part(m, q, E, [0., 2.97, 1.], [k + 0.2, 0.12, 2.2], 0xb8a058);
    part(m, q, E, [0., 5.33, 1.], [k + 0.2, 0.12, 2.2], 0x5c4c34);
    say(m, q, E, [0., 4.52, 2.06], "FILLMORE", k / 98., 0xff70d0);
    say(m, q, E, [0., 3.4, 2.06], "AUDITORIUM", k / 210., 0xffd890);
    neon_box(m, q, E, [0., 4.15, 2.06], k - 0.3, 2.15, 0x9060ff);
    for i in 0..(k / 0.6) as usize {
        let x = i as f32 * 0.6 - k / 2. + 0.3;
        m.glow(|m| part(m, q, E, [x, 2.9, 1.8], [0.14, 0.05, 0.14], 0xffe0a0));
    }
}

/// Voodoo Doughnut: all pink, a black awning full of doughnuts, and the man himself in
/// his top hat on the gable.
pub(super) fn voodoo(m: &mut Mesh, q: V, w: f32, d: f32) {
    shell(m, q, E, [w, 4.6, d], PINKISH, PINKISH);
    // Gable in the middle, higher than the tiled eaves beside it.
    let g = w * 0.27;
    let p = |x: f32, y: f32, z: f32| pt(on(q, E, x, z), y);
    for (z, s) in [(0.14, 1.), (-0.4, 0.8)] {
        m.quad(
            [p(-g, 3., z), p(g, 3., z), p(g, 5.8, z), p(-g, 5.8, z)],
            PINKISH,
            s,
        );
        m.tri(p(-g, 5.8, z), p(g, 5.8, z), p(0., 6.8, z), PINKISH, s);
    }
    for s in [-1., 1.] {
        m.quad(
            [
                p(s * g, 5.8, 0.2),
                p(0., 6.8, 0.2),
                p(0., 6.8, -0.46),
                p(s * g, 5.8, -0.46),
            ],
            COCOA,
            1.,
        );
        m.quad(
            [
                p(s * g, 3., 0.14),
                p(s * g, 3., -0.4),
                p(s * g, 5.8, -0.4),
                p(s * g, 5.8, 0.14),
            ],
            PINKISH,
            0.9,
        );
        // Tiles either side.
        let n = ((w / 2. - g) / 0.3) as usize;
        for i in 0..n {
            let x = s * (g + 0.17 + i as f32 * 0.3);
            bar(m, p(x, 5.3, -1.1), p(x, 4.6, 0.55), 0.2, 0.2, 0x6a5648, 5);
        }
    }
    // The round sign.
    let (y, z) = (5.3, 0.16);
    disc(m, q, E, [0., y, z], 1.18, 0.12, INK);
    disc(m, q, E, [0., y, z + 0.1], 1.08, 0.05, BONE);
    disc(m, q, E, [0., y - 0.02, z + 0.12], 0.94, 0.05, 0xd8a850);
    // Top hat, face, white suit and open arms.
    let z = z + 0.2;
    for (x, dy, a, b, k) in [
        (0., 1.18, 0.5, 0.62, INK),
        (0., 0.86, 0.86, 0.1, INK),
        (0., 0.95, 0.52, 0.09, 0xb03a5c),
        (0., 0.55, 0.42, 0.54, COCOA),
        (0., -0.2, 0.74, 0.95, BONE),
        (0., -0.12, 0.2, 0.8, INK),
        (-0.62, -0.02, 0.62, 0.22, BONE),
        (0.62, -0.02, 0.62, 0.22, BONE),
        (-0.98, 0.1, 0.18, 0.26, COCOA),
        (0.98, 0.1, 0.18, 0.26, COCOA),
        (-0.1, 0.64, 0.1, 0.12, BONE),
        (0.1, 0.64, 0.1, 0.12, BONE),
        (0., 0.4, 0.24, 0.05, BONE),
    ] {
        let lift = if a < 0.3 && k == BONE { 0.05 } else { 0. };
        part(m, q, E, [x, y + dy, z + lift], [a, b, 0.06], k);
    }
    // Awning with a doughnut on every stripe.
    let q1 = q + V(0., 0.02);
    awning(m, q1, E, 0., w - 0.2, 2.75, [NIGHT, NIGHT]);
    part(m, q, E, [0., 2.86, 1.12], [w - 0.2, 0.86, 0.06], NIGHT);
    let n = (w / 1.25) as usize;
    for i in 0..n {
        let x = (i as f32 + 0.5) * (w - 0.5) / n as f32 - (w - 0.5) / 2.;
        let icing = [0xf08cc0, 0x5a3420, 0xf0e0c0, 0x8a5cc0, 0xe8b040, 0xd84848][i % 6];
        doughnut(m, q, E, [x, 2.88, 1.15], 0.35, icing, NIGHT);
    }
    panes(m, q, E, (-w / 2. + 0.3, -0.75), 2, INK, 0xe8b878);
    panes(m, q, E, (0.75, w / 2. - 0.3), 2, INK, 0xe8b878);
    door(m, q, E, 0., INK);
    say(
        m,
        q,
        E,
        [0., 3.72, 0.22],
        "VOODOO DOUGHNUT",
        w / 104.,
        0xfff0e0,
    );
    // Trays of the good stuff in the window.
    for i in 0..10 {
        let x = if i < 5 { -w / 2. + 0.6 } else { 1. } + (i % 5) as f32 * w * 0.075;
        let icing = [0xf08cc0, 0x5a3420, 0xe8b040][i % 3];
        doughnut(
            m,
            q,
            E,
            [x, 1.1 + (i % 2) as f32 * 0.6, 0.1],
            0.19,
            icing,
            0xe8b878,
        );
    }
}
/// A sign on the roof that keeps to a building's front, on two rusty legs.
fn on_roof(m: &mut Mesh, q: V, f: V, [x, y, z]: Pt, w: f32, h: f32, back: u32) {
    for s in [-0.36, 0.36] {
        let at = [x + s * w, y - h / 2. - 0.35, z - 0.2];
        part(m, q, f, at, [0.12, 1.1, 0.12], RUST);
    }
    part(m, q, f, [x, y, z], [w, h, 0.26], back);
}

/// Pete's Kitchen never closes. Its neon cook has been flipping pancakes for decades.
pub(super) fn petes(m: &mut Mesh, q: V, w: f32, d: f32) {
    shell(m, q, E, [w, 3.7, d], BONE, 0xa8302c);
    for (y, k) in [(0.25, 0xa8302c), (2.95, 0xa8302c), (3.2, JADE)] {
        part(m, q, E, [0., y, 0.14], [w + 0.1, 0.2, 0.24], k);
    }
    panes(m, q, E, (-w / 2. + 0.3, w / 2. - 2.), 4, STEEL, 0xf0c078);
    door(m, q, E, w / 2. - 1.1, 0xa8302c);
    // Red stools and a counter behind the glass.
    for i in 0..6 {
        let x = -w / 2. + 0.8 + i as f32 * (w - 3.) / 5.4;
        part(m, q, E, [x, 1.12, 0.08], [0.34, 0.14, 0.05], 0xc83430);
        part(m, q, E, [x, 0.9, 0.08], [0.08, 0.4, 0.04], STEEL);
    }
    awning(m, q, E, 0., w - 0.2, 2.8, [0xa8302c, BONE]);
    let c = -w * 0.08;
    on_roof(m, q, E, [c, 5.3, -0.5], w * 0.55, 2.5, 0x1c3a34);
    let s = w / 7.6;
    say(m, q, E, [c, 5.86, -0.34], "PETE'S", 0.1 * s, 0xff4a3c);
    say(m, q, E, [c, 4.7, -0.34], "KITCHEN", 0.088 * s, 0x8cffcc);
    neon_box(m, q, E, [c, 5.3, -0.34], w * 0.53, 2.35, 0x50e8b0);
    // The cook's own panel, higher than the name.
    let at = petes_cook(q, w);
    on_roof(m, at, E, [0., 5.7, 0.], 2.3, 3.2, 0x1c3a34);
    neon_box(m, at, E, [0., 5.7, 0.16], 2.15, 3.05, RED);
    m.glow(|m| {
        for (x, y, a, b, k) in [
            // Hat, face, apron, legs.
            (-0.35, 6.72, 0.62, 0.3, 0xfff4e0),
            (-0.35, 6.5, 0.5, 0.16, 0xfff4e0),
            (-0.35, 6.24, 0.42, 0.36, 0xf0a880),
            (-0.35, 5.6, 0.72, 0.86, 0xfff4e0),
            (-0.35, 5.62, 0.1, 0.8, 0xff4a3c),
            (-0.52, 4.95, 0.2, 0.44, 0x58b4ff),
            (-0.18, 4.95, 0.2, 0.44, 0x58b4ff),
            // Arm and pan.
            (0.18, 5.78, 0.44, 0.16, 0xf0a880),
            (0.66, 5.72, 0.62, 0.1, 0x9ab8c8),
        ] {
            part(m, at, E, [x, y, 0.16], [a, b, 0.05], k);
        }
    });
    say(m, at, E, [0., 4.42, 0.17], "24 HRS", 0.042, 0xffe090);
}
fn petes_cook(q: V, w: f32) -> V {
    q + V(w / 2. - 1.05, -0.5)
}

/// The 1UP: pinball below, neon above.
pub(super) fn one_up(m: &mut Mesh, q: V, w: f32, d: f32) {
    shell(m, q, E, [w, 4.5, d], 0x896062, NIGHT);
    part(m, q, E, [0., 1.5, 0.04], [w - 0.2, 3., 0.12], NIGHT);
    panes(m, q, E, (-w / 2. + 0.4, -0.8), 3, NIGHT, 0x6a48c8);
    panes(m, q, E, (0.8, w / 2. - 0.4), 3, NIGHT, 0x6a48c8);
    door(m, q, E, 0., 0x3c2460);
    // Cabinets with their screens on.
    for i in 0..8 {
        let side = if i < 4 { -1. } else { 1. };
        let x = side * (1.35 + (i % 4) as f32 * (w - 3.6) / 7.);
        let k = [0xd84848, 0x3c8ad8, 0xe8b040, 0x48b868][i % 4];
        part(m, q, E, [x, 1.4, 0.08], [0.56, 1.3, 0.05], k);
        m.glow(|m| part(m, q, E, [x, 1.68, 0.12], [0.4, 0.36, 0.03], 0xa8f8e8));
        part(m, q, E, [x, 1.25, 0.13], [0.5, 0.1, 0.05], INK);
    }
    on_roof(m, q, E, [-w * 0.12, 5.95, -0.4], w * 0.7, 2.2, NIGHT);
    let s = w / 10.4;
    say(
        m,
        q,
        E,
        [-w * 0.12, 6.36, -0.24],
        "THE 1UP",
        0.118 * s,
        0x6cff5a,
    );
    say(
        m,
        q,
        E,
        [-w * 0.12, 5.3, -0.24],
        "ARCADE BAR",
        0.056 * s,
        0xffd070,
    );
    neon_box(m, q, E, [-w * 0.12, 5.95, -0.24], w * 0.68, 2.05, 0xff3a8c);
    on_roof(m, q, E, [w * 0.37, 5.95, -0.4], w * 0.22, 2.2, NIGHT);
    neon_box(m, q, E, [w * 0.37, 5.95, -0.24], w * 0.2, 2.05, AQUA);
    part(m, q, E, [0., 3.55, 0.16], [w - 0.6, 0.62, 0.2], 0x2c2440);
    say(
        m,
        q,
        E,
        [0., 3.55, 0.28],
        "INSERT COIN",
        0.058 * s,
        0xff9a50,
    );
}
/// Its mascot, one row of pixels at a time. It hops from foot to foot in `live`.
const MASCOT: [[u16; 8]; 2] = [
    [0x070, 0x0f8, 0x1fc, 0x376, 0x7ff, 0x154, 0x222, 0x401],
    [0x070, 0x0f8, 0x1fc, 0x376, 0x7ff, 0x154, 0x088, 0x104],
];

/// Denver Biscuit Company, in the corner bar it shares with a pizza counter.
pub(super) fn biscuits(m: &mut Mesh, q: V, w: f32, d: f32) {
    shell(m, q, E, [w, 4.4, d], 0xad5438, 0x2c4a50);
    // Two shop fronts and a walk-up window.
    panes(m, q, E, (-w / 2. + 0.4, -w * 0.12), 3, 0x2c4a50, 0xf0b468);
    door(m, q, E, -w * 0.04, 0x2c7a84);
    panes(m, q, E, (w * 0.05, w * 0.24), 1, 0x2c4a50, 0xf0b468);
    part(
        m,
        q,
        E,
        [w * 0.37, 1.55, 0.06],
        [w * 0.2, 2.6, 0.14],
        0xa8302c,
    );
    m.glow(|m| {
        part(
            m,
            q,
            E,
            [w * 0.37, 1.9, 0.14],
            [w * 0.16, 1.2, 0.05],
            0xffd890,
        )
    });
    part(m, q, E, [w * 0.37, 1.22, 0.4], [w * 0.19, 0.1, 0.5], STEEL);
    say(m, q, E, [w * 0.37, 2.72, 0.16], "PIZZA", 0.06, 0xffe0a0);
    awning(m, q, E, -w * 0.13, w * 0.68, 2.8, [0x2c7a84, BONE]);
    // The long painted sign.
    let c = -w * 0.1;
    part(m, q, E, [c, 3.8, 0.16], [w * 0.76, 0.86, 0.16], BONE);
    let size = w * 0.72 / 126.;
    ink(
        m,
        q,
        E,
        [c, 3.8, 0.26],
        "DENVER BISCUIT COMPANY",
        size,
        0x7a3420,
    );
    // The bar's name on the roof, and a biscuit as big as a car.
    on_roof(m, q, E, [w * 0.2, 5.6, -0.5], w * 0.52, 1.7, 0x1c3a44);
    say(
        m,
        q,
        E,
        [w * 0.2, 6., -0.34],
        "ATOMIC",
        w * 0.0061,
        0xff9a40,
    );
    say(
        m,
        q,
        E,
        [w * 0.2, 5.16, -0.34],
        "COWBOY",
        w * 0.0061,
        0x70f0ff,
    );
    neon_box(m, q, E, [w * 0.2, 5.6, -0.34], w * 0.5, 1.55, AMBER);
    let b = pt(on(q, E, -w * 0.27, -1.7), 0.);
    let at = |y: f32| [b[0], y, b[2]];
    part(m, q, E, [-w * 0.27, 4.8, -1.7], [2.2, 0.6, 1.8], 0x2c4a50);
    for (y, h, a, b, k) in [
        (5.1, 0.1, 1.8, 1.8, BONE),
        (5.2, 0.16, 1.2, 1.42, 0xb8702c),
        (5.36, 0.3, 1.42, 1.34, 0xe8bc74),
        (5.66, 0.1, 1.5, 1.5, 0xf0d048),
        (5.76, 0.12, 1.46, 1.36, 0xa8382c),
        (5.88, 0.34, 1.32, 1.44, 0xe8bc74),
        (6.22, 0.2, 1.44, 1.3, 0xc8843c),
        (6.42, 0.16, 1.3, 0.95, 0xd09044),
        (6.58, 0.08, 0.95, 0.3, 0xd89c50),
    ] {
        bar(m, at(y), at(y + h), a, b, k, 24);
    }
    // Butter, slowly leaving.
    part(m, q, E, [-w * 0.27, 6.74, -1.7], [0.7, 0.2, 0.6], 0xf8e080);
}

/// Lost Lake: a small music bar in a strip of shops, with the lake in neon.
pub(super) fn lost_lake(m: &mut Mesh, q: V, w: f32, d: f32) {
    shell(m, q, E, [w, 4., d], 0x3c4a5c, 0x2c2a34);
    part(m, q, E, [0., 1.5, 0.05], [w - 0.4, 2.9, 0.12], 0x2a3038);
    // Knotty pine around two small windows.
    for i in 0..(w / 0.4) as usize {
        let x = i as f32 * 0.4 - w / 2. + 0.35;
        let k = [0x6a4e39, 0x603e26, 0x67442e][i % 3];
        part(m, q, E, [x, 1.5, 0.12], [0.34, 2.8, 0.06], k);
    }
    for x in [-w * 0.3, w * 0.3] {
        part(m, q, E, [x, 1.7, 0.16], [1.7, 1.2, 0.06], INK);
        m.glow(|m| part(m, q, E, [x, 1.7, 0.2], [1.5, 1., 0.03], 0x3c88b8));
    }
    neon(
        m,
        q,
        E,
        0.28,
        &[
            (-w * 0.3 - 0.5, 1.5),
            (-w * 0.3 - 0.2, 2.),
            (-w * 0.3 + 0.1, 1.5),
        ],
        LIME,
    );
    say(m, q, E, [w * 0.3, 1.7, 0.24], "OPEN", 0.05, 0xff5040);
    door(m, q, E, 0., 0x7a3420);
    on_roof(m, q, E, [0., 5.6, -0.4], w - 0.4, 2.7, 0x101c30);
    let s = w / 8.;
    say(m, q, E, [0., 6.15, -0.24], "LOST LAKE", 0.105 * s, 0x8ce0ff);
    say(
        m,
        q,
        E,
        [-w * 0.16, 5.2, -0.24],
        "LOUNGE",
        0.055 * s,
        0xffb070,
    );
    neon_box(m, q, E, [0., 5.6, -0.24], w - 0.65, 2.55, 0x3c78ff);
    // Pines and the moon over the water.
    for (x, h) in [(w * 0.2, 0.6), (w * 0.27, 0.8), (w * 0.34, 0.55)] {
        let y = 4.72;
        neon(
            m,
            q,
            E,
            -0.22,
            &[(x - 0.24, y), (x, y + h), (x + 0.24, y), (x - 0.24, y)],
            LIME,
        );
    }
    m.glow(|m| disc(m, q, E, [w * 0.42, 5.3, -0.24], 0.2, 0.05, 0xfff0c0));
}

const SEVEN: [u32; 3] = [0xe06a28, 0x2f8a58, 0xc83430];
/// Red, orange and green around a shop, all the way along `w` at height `y`.
fn stripes(m: &mut Mesh, q: V, f: V, y: f32, w: f32) {
    for (i, k) in SEVEN.into_iter().enumerate() {
        let y = y - i as f32 * 0.24;
        m.glow(|m| part(m, q, f, [0., y, 0.2], [w, 0.18, 0.08], shade(k)));
    }
}
/// Lit plastic is dimmer than neon.
fn shade(k: u32) -> u32 {
    let part = |n: u32| ((k >> n & 255) * 3 / 4) << n;
    part(16) | part(8) | part(0)
}
/// The square sign: a big 7 with the rest of the name across it.
fn seven(m: &mut Mesh, q: V, f: V, y: f32, r: f32) {
    part(m, q, f, [0., y, 0.], [r * 2.2, r * 2.2, 0.3], 0x2f6a4c);
    for s in [1., -1.] {
        let g = f * s;
        m.glow(|m| part(m, q, g, [0., y, 0.16], [r * 2., r * 2., 0.04], 0xc8c4b4));
        for (x, dy, a, b, k) in [
            (0., 0.62, 1.4, 0.36, 0xe06a28),
            (0.46, 0.4, 0.46, 0.3, 0xe06a28),
            (0.32, 0.14, 0.44, 0.3, 0xd84c28),
            (0.1, -0.42, 0.42, 0.44, 0xc83430),
            (0.02, -0.72, 0.42, 0.34, 0xc83430),
        ] {
            let at = [x * r, y + dy * r, 0.2];
            m.glow(|m| part(m, q, g, at, [a * r, b * r, 0.04], k));
        }
        m.glow(|m| {
            part(
                m,
                q,
                g,
                [0., y - 0.1 * r, 0.23],
                [1.76 * r, 0.4 * r, 0.04],
                0xc8c4b4,
            )
        });
        ink(
            m,
            q,
            g,
            [0., y - 0.1 * r, 0.26],
            "ELEVEN",
            r * 0.043,
            0x1f6a40,
        );
    }
}
/// The 7-Eleven across from the Ogden, open since before anybody went to bed.
pub(super) fn seven_eleven(m: &mut Mesh, q: V, f: V, w: f32, d: f32) {
    shell(m, q, f, [w, 3.5, d], 0xc8bca8, 0x5c5450);
    // Its brown brick base goes all the way round.
    part(m, q, f, [0., 0.4, 0.04], [w, 0.8, 0.12], 0x904c39);
    panes(m, q, f, (-w / 2. + 0.4, w * 0.12), 4, STEEL, 0xe8f0d8);
    door(m, q, f, w * 0.2, STEEL);
    panes(m, q, f, (w * 0.28, w / 2. - 0.4), 1, STEEL, 0xe8f0d8);
    // Posters for things nobody should eat at this hour.
    for i in 0..6 {
        let x = -w / 2. + 1. + i as f32 * w * 0.1;
        let k = [0xc83430, 0xe8b040, 0x2f8a58, 0x3c8ad8][i % 4];
        part(m, q, f, [x, 1.2, 0.1], [0.62, 0.8, 0.03], k);
        disc(m, q, f, [x, 1.26, 0.12], 0.17, 0.02, BONE);
    }
    part(m, q, f, [0., 3.2, 0.12], [w + 0.1, 0.95, 0.14], BONE);
    stripes(m, q, f, 3.44, w + 0.1);
    // Round the corner towards the street the stripes go on.
    let (x, g) = if f.1 > 0.5 { (w / 2., E) } else { (-w / 2., W) };
    stripes(m, on(q, f, x, -d / 2.), g, 3.44, d);
    part(m, q, f, [-w * 0.24, 3.2, 0.3], [4.4, 1.1, 0.12], 0xc8c4b4);
    ink(m, q, f, [-w * 0.24, 3.2, 0.38], "7-ELEVEN", 0.085, 0x1f6a40);
    // Ice chest, propane cage and a bin.
    part(m, q, f, [w * 0.36, 0.75, 0.75], [1.5, 1.5, 0.8], 0xb8ccd4);
    ink(m, q, f, [w * 0.36, 1.05, 1.17], "ICE", 0.05, 0x2050a0);
    part(m, q, f, [-w * 0.44, 0.7, 0.7], [0.9, 1.4, 0.7], STEEL);
}
/// Two pumps on an island under a canopy that clears when somebody walks below.
pub(super) fn pumps(m: &mut Mesh, p: V, w: f32, d: f32) {
    part(m, p, E, [0., 0.1, 0.], [w, 0.2, d], 0xa89a88);
    for s in [-1., 1.] {
        let x = s * w * 0.27;
        part(m, p, E, [x, 0.95, 0.], [0.95, 1.5, 0.6], BONE);
        part(m, p, E, [x, 1.62, 0.], [1., 0.22, 0.66], 0xc83430);
        for t in [-1., 1.] {
            m.glow(|m| part(m, p, E * t, [x * t, 1.3, 0.32], [0.6, 0.3, 0.03], 0x90b8a0));
            part(m, p, E * t, [x * t, 0.8, 0.33], [0.7, 0.36, 0.04], 0x2f8a58);
        }
        bar(
            m,
            [p.0 + x + 0.52, 1.3, p.1],
            [p.0 + x + 0.62, 0.4, p.1 + 0.1],
            0.04,
            0.04,
            INK,
            5,
        );
    }
    let start = m.0.len();
    for s in [-1., 1.] {
        part(
            m,
            p,
            E,
            [s * (w / 2. - 0.2), 2.2, 0.],
            [0.26, 4.4, 0.26],
            BONE,
        );
    }
    let (cw, cd) = (w + 3., d + 4.);
    part(m, p, E, [0., 4.6, 0.], [cw, 0.5, cd], 0xc8c4b4);
    part(
        m,
        p,
        E,
        [0., 4.88, 0.],
        [cw - 0.3, 0.08, cd - 0.3],
        0x8a8890,
    );
    let edge = |m: &mut Mesh, q: V, f: V, w: f32| {
        for (i, k) in [SEVEN[2], SEVEN[0]].into_iter().enumerate() {
            let y = 4.7 - i as f32 * 0.2;
            m.glow(|m| part(m, q, f, [0., y, 0.02], [w, 0.14, 0.05], shade(k)));
        }
    };
    edge(m, p + V(0., cd / 2.), E, cw);
    edge(m, p - V(cw / 2., 0.), W, cd);
    wolf::cutaway(m, start);
}
/// Its sign on a pole at the corner, with tonight's price of a full tank.
pub(super) fn seven_pole(m: &mut Mesh, q: V) {
    part(m, q, CAM, [0., 2.6, 0.], [0.3, 5.2, 0.3], STEEL);
    seven(m, q, CAM, 6., 1.15);
    part(m, q, CAM, [0., 4.2, 0.], [2.5, 0.9, 0.26], NIGHT);
    say(m, q, CAM, [0., 4.2, 0.17], "4.20", 0.075, 0xff5040);
}
/// What is left of other people's Saturday.
pub(super) fn tires(m: &mut Mesh, p: V, w: f32) {
    for i in 0..5 {
        let x = (i as f32 - 2.) * w * 0.2;
        for j in 0..[4, 5, 3, 5, 4][i] {
            let y = 0.03 + j as f32 * 0.31;
            let q = p + V(x + 0.04 * (i + j) as f32 % 0.1, 0.05 * (j % 3) as f32);
            bar(m, pt(q, y), pt(q, y + 0.28), 0.5, 0.5, 0x26252a, 14);
            bar(m, pt(q, y + 0.27), pt(q, y + 0.3), 0.27, 0.27, 0x4a4c50, 10);
        }
    }
    let q = p + V(0., 0.75);
    part(m, q, CAM, [0., 1.5, 0.], [2.2, 0.7, 0.06], CREAM);
    ink(m, q, CAM, [0., 1.5, 0.05], "MOSTLY ROUND", 0.026, 0x8c1c1c);
}

/// Where the places with moving parts stand, for `live`: Pete's, the 1UP and Lost Lake,
/// each with its width.
pub(super) type Spots = [(V, f32); 3];
pub(super) fn live_signs(m: &mut Mesh, lights: &mut Vec<Light>, t: f32, spots: Spots) {
    let [(petes, pw), (arcade, aw), (lake, lw)] = spots;
    m.glow(|m| {
        // Three pancakes in the air, one after another.
        let at = petes_cook(petes, pw);
        for i in 0..3 {
            let u = (t * 0.7 + i as f32 / 3.).fract();
            let (x, y) = (0.66 + 0.1 * (u * 6.).sin(), 5.86 + 3.6 * u * (1. - u));
            let tilt = V(1., 0.).rot(u * std::f32::consts::TAU);
            let a = V(0.24 * tilt.0, 0.24 * tilt.1);
            let n = V(-tilt.1, tilt.0) * 0.05;
            let p = |s: f32, v: f32| {
                pt(
                    on(at, E, x + a.0 * s + n.0 * v, 0.24),
                    y + a.1 * s + n.1 * v,
                )
            };
            m.quad(
                [p(-1., -1.), p(1., -1.), p(1., 1.), p(-1., 1.)],
                0xffc060,
                1.,
            );
            m.quad(
                [p(-1., 1.), p(1., 1.), p(1., -1.), p(-1., -1.)],
                0xffc060,
                1.,
            );
        }
        // The arcade's mascot, on the roof beside the name.
        let rows = MASCOT[(t * 2.) as usize % 2];
        let hop = 0.1 * (t * 6.3).sin().abs();
        let s = aw * 0.0175;
        for (j, bits) in rows.iter().enumerate() {
            for i in (0..11).filter(|i| bits & (1 << i) != 0) {
                let x = aw * 0.37 + (i as f32 - 5.) * s;
                let y = 5.15 + hop + (8 - j) as f32 * s;
                let c = |a: f32, b: f32| pt(on(arcade, E, x + a * s, -0.22), y + b * s);
                m.quad(
                    [
                        c(-0.46, -0.46),
                        c(0.46, -0.46),
                        c(0.46, 0.46),
                        c(-0.46, 0.46),
                    ],
                    0x6cff5a,
                    1.,
                );
            }
        }
    });
    // Ripples on the lake.
    for i in 0..2 {
        let y = 4.62 - i as f32 * 0.16;
        let wave: [(f32, f32); 7] = std::array::from_fn(|j| {
            let x = lw * (0.12 + 0.05 * j as f32);
            (x, y + 0.05 * (t * 2.4 + j as f32 * 1.9 + i as f32).sin())
        });
        neon(m, lake, E, -0.2, &wave, 0x58b4ff);
    }
    for (q, h, reach, k, power) in [
        (petes, 4.4, 11., 0xff7050, 24.),
        (arcade, 5., 12., 0x90ff70, 22.),
        (lake, 4.6, 11., 0x5098ff, 24.),
    ] {
        lights.push(light(q + V(0., 1.8), h, reach, k, power));
    }
}
