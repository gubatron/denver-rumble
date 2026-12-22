use super::colfax::*;
use super::*;
use crate::render::light::light;
/// Colfax for King of the Hill. The small arena's blocks sit in the middle. Around
/// them: the Fillmore and a storage yard and car lot to the west, the Ogden and the
/// motel court to the east, garden flats to the north and bungalows to the south.
pub(super) const SCENE: Scene = Scene {
    focus: V(-5.2, -20.4),
    reach: 26.,
    signs: ARENA.signs,
    build,
    live,
};
const GRASS: u32 = 0x558b44;
/// Flat ground from corner to corner, with its top at `y`.
fn slab(m: &mut Mesh, a: V, b: V, y: f32, k: u32) {
    m.quad(
        [pt(a, y), pt(V(b.0, a.1), y), pt(b, y), pt(V(a.0, b.1), y)],
        k,
        1.,
    );
}
/// Paving with joints, and a kerb along the side nearest the avenue.
fn paving(m: &mut Mesh, a: V, b: V) {
    slab(m, a, b, 0.011, WALK);
    let (mut x, mut z) = (a.0 + 2., a.1 + 2.);
    while x < b.0 {
        m.line(V(x, a.1), V(x, b.1), 0.017, 0.05, 0x5e5a56);
        x += 2.;
    }
    while z < b.1 - 0.4 {
        m.line(V(a.0, z), V(b.0, z), 0.017, 0.05, 0x5e5a56);
        z += 2.;
    }
    for z in [a.1, b.1] {
        m.line(V(a.0, z), V(b.0, z), 0.023, 0.24, 0xb4ada0);
    }
}
fn dashes(m: &mut Mesh, a: V, b: V, k: u32) {
    let d = (b - a).unit();
    for i in 0..((b - a).len() / 3.) as i32 {
        let q = a + d * (i as f32 * 3. + 0.8);
        m.line(q, q + d * 1.5, 0.013, 0.11, k);
    }
}
/// Bars across a street, laid out along `a` to `b`.
fn zebra(m: &mut Mesh, a: V, b: V, wide: f32) {
    let d = (b - a).unit();
    for i in 0..=((b - a).len() / 1.5) as i32 {
        let q = a + d * (i as f32 * 1.5);
        m.line(q - out(d) * wide, q + out(d) * wide, 0.014, 0.7, 0xd2d0c0);
    }
}
fn land(m: &mut Mesh) {
    ground(m);
    for s in [-1., 1.] {
        let span = |m: &mut Mesh, x: (f32, f32), z: (f32, f32), y: f32, k: u32| {
            let (a, b) = (s * x.0, s * x.1);
            slab(m, V(a.min(b), z.0), V(a.max(b), z.1), y, k);
        };
        let paved = |m: &mut Mesh, x: (f32, f32), z: (f32, f32)| {
            let (a, b) = (s * x.0, s * x.1);
            paving(m, V(a.min(b), z.0), V(a.max(b), z.1));
        };
        paved(m, (54.5, 63.5), (-34.6, -12.));
        paved(m, (34.5, 63.5), (6., 10.6));
        paved(m, (70.5, 110.), (-51., -12.));
        paved(m, (70.5, 110.), (6., 54.));
        // Yards behind the venues, courts behind the avenue.
        span(m, (34.5, 63.5), (-51., -34.6), 0.024, LOT);
        span(m, (34.5, 63.5), (10.6, 42.4), 0.012, LOT);
        span(m, (34.5, 63.5), (43.4, 52.6), 0.012, GRASS);
        for i in 0..6 {
            let x = s * (36.4 + i as f32 * 3.6);
            m.line(V(x, -50.), V(x, -45.), 0.03, 0.1, 0xb9b29a);
        }
        for z in [12.6, 17.8, 23.6] {
            for x in [36.8, 46.2] {
                m.line(V(s * x, z), V(s * (x + 6.4), z), 0.018, 0.1, 0xb9b29a);
            }
        }
        for z in [-4.9, -4.65, -1.35, -1.1] {
            for (a, b) in [(35., 62.), (72., 108.)] {
                m.line(V(s * a, z), V(s * b, z), 0.012, 0.11, 0xd8a030);
            }
        }
        for z in [-8.4, 2.4] {
            dashes(m, V(s * 35., z), V(s * 62., z), PAINT);
            dashes(m, V(s * 72., z), V(s * 108., z), PAINT);
        }
        for (x, w) in [(36.2, 1.1), (62., 1.1)] {
            zebra(m, V(s * x, -11.2), V(s * x, 5.4), w);
        }
        for z in [-13.6, 7.4] {
            zebra(m, V(s * 64.7, z), V(s * 69.6, z), 1.);
        }
        for (a, b) in [(-60., -15.), (9., 60.)] {
            dashes(m, V(s * 67., a), V(s * 67., b), 0xd8a030);
        }
        dashes(m, V(s * 31., -50.), V(s * 31., -15.), 0xd8a030);
        dashes(m, V(s * 31., 25.), V(s * 31., 60.), 0xd8a030);
    }
    // The alley, the garden flats' lawn, the back street and front yards.
    slab(m, V(-27., -38.2), V(27., -33.6), 0.024, LOT);
    slab(m, V(-27., -50.6), V(27., -39.), 0.026, GRASS);
    slab(m, V(-1.6, -50.6), V(1.6, -38.2), 0.031, 0xa89a80);
    m.drum(V(0., -43.), 0.03, 0.003, 4., 0xa89a80, 36);
    m.ring(V(0., -43.), 0.038, 3.9, 0.16, 0x7a6e60, 36);
    slab(m, V(-27., 25.4), V(27., 33.4), 0.012, LOT);
    dashes(m, V(-27., 36.9), V(27., 36.9), PAINT);
    paving(m, V(-27., 40.4), V(27., 42.4));
    slab(m, V(-27., 42.4), V(27., 52.6), 0.012, GRASS);
    for (x, w) in [(9., 1.3), (20.6, 1.3), (-9., 1.3), (-20.6, 1.3)] {
        slab(m, V(x + 0.8, 49.6), V(x + 0.8 + w, 52.6), 0.02, 0xa89a88);
    }
    // North and south streets just past the line.
    paving(m, V(-110., -84.), V(110., -58.6));
    paving(m, V(-110., 56.6), V(110., 58.4));
    slab(m, V(-110., 58.4), V(110., 84.), 0.012, GRASS);
    for z in [-55., 54.6] {
        dashes(m, V(-108., z), V(108., z), 0xd8a030);
    }
    // Litter, patches and lost bottles.
    for i in 0..130 {
        let f = i as f32;
        let q = V((f * 37.7) % 150. - 75., (f * 23.3) % 100. - 50.);
        let pool = (38. ..53.).contains(&q.0) && (30. ..42.).contains(&q.1);
        if pool || i % 4 == 3 && q.1.abs() > 38. {
            continue;
        }
        let (v, h) = (E.rot(f * 1.9), 0.04 + 0.00008 * f);
        let k = [0xc9c2ac, 0xa8584a, 0x8c8a78, 0x4c4a50][i % 4];
        m.line(
            q,
            q + v * [0.5, 0.34, 0.9, 1.3][i % 4],
            h,
            [0.36, 0.24, 0.5, 0.9][i % 4],
            k,
        );
    }
}
/// A building inside the field. It fades around players behind it, down to a low
/// plinth that keeps its footprint in sight.
fn fade(m: &mut Mesh, p: V, w: f32, d: f32, draw: impl FnOnce(&mut Mesh)) {
    part(m, p, E, [0., 0.5, 0.], [w - 0.1, 1., d - 0.1], 0x57504e);
    part(m, p, E, [0., 0.98, 0.], [w - 0.7, 0.1, d - 0.7], 0x7a7068);
    let start = m.0.len();
    draw(m);
    wolf::cutaway(m, start);
}
/// Brick flats with stacked balconies and laundry out to dry.
fn garden_flats(m: &mut Mesh, q: V, w: f32, d: f32, n: usize) {
    let wall = [0x975645, 0xc49474, 0xa85440, 0x896062][n % 4];
    walk_up(m, q, [w, 5.8, d], wall, CREAM, 2);
    part(m, q, E, [0., 1.2, 0.05], [1.2, 2.4, 0.14], 0x3f5a50);
    m.glow(|m| part(m, q, E, [0., 2.65, 0.2], [0.5, 0.16, 0.2], LIT));
    for x in [-3., 3.] {
        window(m, q, E, x, 1.5, 1.3, 1.3, CREAM);
        part(m, q, E, [x, 3.3, 0.45], [2.2, 0.12, 0.9], 0xa89a90);
        for i in 0..6 {
            part(
                m,
                q,
                E,
                [x - 1.05 + i as f32 * 0.42, 3.7, 0.86],
                [0.04, 0.7, 0.04],
                INK,
            );
        }
        part(m, q, E, [x, 4.05, 0.86], [2.2, 0.06, 0.06], INK);
    }
    for i in 0..4 {
        let k = [0x8a5a5c, 0x5a7078, 0xb0a48c, 0x6a6a4c][(i + n) % 4];
        part(
            m,
            q,
            E,
            [-3.8 + i as f32 * 0.5, 3.82, 0.92],
            [0.36, 0.5, 0.03],
            k,
        );
    }
}
/// Drive-up storage: one orange door after another, and a sign about time.
fn storage(m: &mut Mesh, q: V, w: f32, d: f32) {
    shell(m, q, W, [w, 5.6, d], 0xb0a48c, 0xb0582c);
    for i in 0..10 {
        let x = i as f32 * 2.85 - 12.8;
        for (y, h) in [(1.3, 2.5), (4.05, 1.7)] {
            part(m, q, W, [x, y, 0.04], [2.1, h, 0.12], 0xb0582c);
            for j in 0..5 {
                let y = y - h / 2. + (j as f32 + 0.5) * h / 5.;
                part(m, q, W, [x, y, 0.12], [2., 0.05, 0.05], 0x7a3a20);
            }
        }
        part(m, q, W, [x + 1.42, 1.5, 0.08], [0.24, 3., 0.2], 0x8a8074);
        m.glow(|m| part(m, q, W, [x + 1.42, 2.75, 0.22], [0.2, 0.14, 0.12], LIT));
    }
    part(m, q, W, [0., 6.7, -0.4], [15., 1.5, 0.24], 0x2b2630);
    say(m, q, W, [0., 6.7, -0.24], "24HR STORAGE", 0.17, 0xffa050);
}
/// One-story corner shops: tobacco, records, plants, wigs.
fn corner_shop(m: &mut Mesh, q: V, w: f32, d: f32, n: usize) {
    let (wall, trim, name, glow) = [
        (0x54707a, CREAM, "VINYL", 0x70d8ff),
        (0x7a5a78, 0x3a2c40, "WIGS", 0xff78c0),
        (0x9a7a4c, 0x5c2c24, "DONUTS", 0xffb060),
        (0x4c6a54, CREAM, "SMOKES", 0x90ff80),
    ][n % 4];
    shell(m, q, E, [w, 3., d], wall, trim);
    front(m, q, E, w - 0.6, 1, trim, 0xd8a868);
    awning(m, q, E, 0., w - 0.2, 2.55, [wall, CREAM]);
    window(m, on(q, E, -w / 2., -d / 2.), W, 0., 1.5, 1.6, 1.2, trim);
    part(m, q, E, [0., 4., -0.5], [w - 0.3, 1.2, 0.2], INK);
    say(m, q, E, [0., 4., -0.36], name, 0.08, glow);
    neon_box(m, q, E, [0., 4., -0.37], w - 0.5, 1., glow);
}
/// Brick warehouse with the state flag painted on its long west wall.
fn warehouse(m: &mut Mesh, p: V, w: f32, d: f32, flag: bool) {
    let q = p + V(0., d / 2.);
    walk_up(
        m,
        q,
        [w, 5.8, d],
        if flag { 0x904c39 } else { 0xbda384 },
        0xa89a88,
        2,
    );
    part(m, q, E, [0., 1.3, 0.06], [2.6, 2.6, 0.14], 0x4a5458);
    let q = p - V(w / 2., 0.);
    if flag {
        for (y, k) in [(4.75, 0x2c4c8c), (3.35, 0xd8d4c8), (1.95, 0x2c4c8c)] {
            part(m, q, W, [0., y, 0.14], [9., 1.4, 0.1], k);
        }
        for i in 0..22 {
            let v = V(1.3, 0.).rot(0.7 + i as f32 * 0.232);
            part(
                m,
                q,
                W,
                [v.0 * SLIM - 0.6, 3.35 + v.1, 0.22],
                [0.5, 0.62, 0.08],
                0xa82c30,
            );
        }
        let c = |z: f32| pt(on(q, W, -0.6, z), 3.35);
        bar(m, c(0.1), c(0.25), 0.95, 0.95, 0xd8a030, 24);
    } else {
        // Three peaks at sunset.
        for i in 0..6 {
            let k = [0x34304c, 0x5c3c5c, 0x8c4a58, 0xb8604c, 0xc88848, 0xd0a860][5 - i];
            part(
                m,
                q,
                W,
                [0., 1.5 + i as f32 * 0.7, 0.14],
                [10., 0.7, 0.1],
                k,
            );
        }
        let v = |x: f32, y: f32, z: f32| pt(on(q, W, x, z), y);
        for (x, h, r, k) in [
            (-2.8, 4.6, 2.1, 0x3c4464),
            (2.6, 4.9, 2.3, 0x44506c),
            (0., 4., 2.4, 0x2c3450),
        ] {
            m.tri(
                v(x - r, 1.2, 0.24),
                v(x + r, 1.2, 0.24),
                v(x, h, 0.24),
                k,
                1.,
            );
            let s = (h - 0.8 - 1.2) / (h - 1.2);
            let r = r * (1. - s);
            m.tri(
                v(x - r, h - 0.8, 0.26),
                v(x + r, h - 0.8, 0.26),
                v(x, h, 0.26),
                0xd8d4c8,
                1.,
            );
        }
    }
}
/// Rapid bus platform, finished except for the buses.
fn platform(m: &mut Mesh, p: V, w: f32, d: f32) {
    part(m, p, E, [0., 0.58, 0.], [w, 1.16, d], 0x9a948a);
    for s in [-1., 1.] {
        part(
            m,
            p,
            E,
            [0., 1.18, s * (d / 2. - 0.2)],
            [w, 0.04, 0.36],
            0xc8a030,
        );
    }
    for i in 0..5 {
        let x = i as f32 * 2.6 - 5.2;
        part(m, p, E, [x, 2.4, 0.], [0.12, 2.5, 0.12], 0x3c4450);
        part(m, p, E, [x, 3.6, 0.], [0.1, 0.1, d], 0x3c4450);
    }
    for z in [-0.9, -0.3, 0.3, 0.9] {
        part(m, p, E, [0., 3.68, z], [w - 0.6, 0.06, 0.12], 0x3c4450);
    }
    part(m, p, E, [0., 0.62, d / 2. + 0.01], [7.4, 0.62, 0.05], INK);
    say(
        m,
        p,
        E,
        [0., 0.62, d / 2. + 0.06],
        "OPENING SOON-ISH",
        0.05,
        AMBER,
    );
}
fn flight_cases(m: &mut Mesh, p: V, w: f32, d: f32) {
    for (x, y, b, h) in [
        (-0.9, 0.45, 1.7, 0.8),
        (0.9, 0.45, 1.7, 0.8),
        (-0.6, 1.28, 2.3, 0.8),
        (1.2, 1.28, 1.1, 0.8),
    ] {
        part(m, p, E, [x, y, 0.], [b, h, d], 0x2c2c36);
        for s in [-1., 1.] {
            part(
                m,
                p,
                E,
                [x, y + s * h * 0.46, d / 2.],
                [b, 0.07, 0.06],
                STEEL,
            );
            part(
                m,
                p,
                E,
                [x + s * b * 0.47, y, d / 2.],
                [0.08, h, 0.06],
                STEEL,
            );
        }
        part(m, p, E, [x, y, d / 2. + 0.02], [0.4, 0.2, 0.03], 0xb0a890);
    }
    part(m, p, E, [0., 0.04, 0.], [w, 0.08, d], INK);
}
fn vending(m: &mut Mesh, p: V, w: f32) {
    for (x, k, g) in [(-0.35, 0x7a2a30, 0xd06058), (0.35, 0x2c4a6a, 0x6098d0)] {
        part(m, p, E, [x, 1.18, 0.], [w / 2. - 0.04, 2.36, w], k);
        m.glow(|m| part(m, p, E, [x, 1.55, w / 2.], [w / 2. - 0.2, 1., 0.05], g));
        part(m, p, E, [x, 0.6, w / 2.], [w / 2. - 0.24, 0.3, 0.05], INK);
    }
}
fn office(m: &mut Mesh, p: V, w: f32, d: f32) {
    let motel = p.0 > 0.;
    let trim = if motel { 0x3f8a88 } else { 0x8a2a38 };
    let q = p + V(0., d / 2.);
    shell(
        m,
        q,
        E,
        [w, 2.95, d],
        if motel { 0xb88c78 } else { 0xa89a7c },
        trim,
    );
    window(m, q, E, -1.2, 1.5, 1.6, 1.1, CREAM);
    part(m, q, E, [1.3, 1.1, 0.05], [0.95, 2.1, 0.1], trim);
    window(m, p - V(w / 2., 0.), W, 0., 1.5, 1.2, 1.1, CREAM);
    let text = if motel { "OFFICE" } else { "NO REFUNDS" };
    part(m, q, E, [0., 3.75, -0.4], [w - 0.4, 0.8, 0.16], INK);
    say(
        m,
        q,
        E,
        [0., 3.75, -0.29],
        text,
        if motel { 0.09 } else { 0.065 },
        0xffc860,
    );
}
fn blocks(m: &mut Mesh, layout: &[Cover]) {
    for &Cover(p, r, k) in layout {
        let (w, d) = (r.0 * 2., r.1 * 2.);
        let q = p + V(0., r.1);
        let left = p.0 < 0.;
        let n = (p.0.abs() * 0.31 + p.1.abs() * 0.17) as usize + usize::from(left);
        match k {
            22 if w > 10. => platform(m, p, w, d),
            23 if w < 2.2 => {
                let k = [0x6a7480, 0x7a3a34, 0x8c7c4c, 0x3f5a50, 0x9a948a, 0x4c4460][n % 6];
                street::car(m, p, if left { W } else { W * -1. }, k, 0., false);
            }
            23 if w > 3. && d < 2.5 && w < 4. => flight_cases(m, p, w, d),
            25 if w > 14. => fade(
                m,
                p,
                w,
                d,
                |m| if left { diner(m, q) } else { laundry(m, q) },
            ),
            25 if w == 5. && d < 3. => office(m, p, w, d),
            25 if w == 5. => corner_shop(m, q, w, d, n),
            26 if w < 8. => fade(m, p, w, d, |m| bungalow(m, q, n)),
            26 if left => dive_bar(m, q),
            26 => liquor(m, q),
            27 if w > 14. => fade(
                m,
                p,
                w,
                d,
                |m| if left { fillmore(m, q) } else { ogden(m, q) },
            ),
            27 if d > 20. => fade(m, p, w, d, |m| {
                let q = p - V(r.0, 0.);
                if left {
                    storage(m, q, d, w)
                } else {
                    motel(m, q)
                }
            }),
            27 if w > 8. => fade(m, p, w, d, |m| garden_flats(m, q, w, d, n)),
            27 => fade(m, p, w, d, |m| warehouse(m, p, w, d, left == (p.1 < 0.))),
            28 => fade(m, p, w, d, |m| {
                let wall = if left { 0x975645 } else { 0x896062 };
                walk_up(m, q, [w, 7.6, d], wall, CREAM, 2);
                if left { tattoo(m, q, w) } else { pawn(m, q, w) }
            }),
            29 if p.0 == 0. => fade(m, p, w, d, bluebird),
            29 => fade(m, p, w, d, |m| {
                let wall = if left { 0xa85440 } else { 0xc49474 };
                walk_up(m, q, [w, 9.6, d], wall, 0xb9ae98, 3);
            }),
            _ => {}
        }
    }
    hotel_signs(m);
}
/// The motel's drained pool, and party lights and a car wash at the car lot.
fn courts(m: &mut Mesh) {
    let (a, b) = (V(40.6, 31.6), V(50.4, 39.4));
    slab(m, a - V(0.9, 0.9), b + V(0.9, 0.9), 0.02, 0xa89a90);
    slab(m, a, b, 0.027, 0x4f8a92);
    slab(m, a + V(5., 0.5), b - V(0.5, 0.5), 0.034, 0x3a6a78);
    slab(m, a + V(6.4, 1.8), b - V(1., 1.6), 0.041, 0x2c4c50);
    for i in 0..5 {
        let z = a.1 + 1.2 + i as f32 * 1.4;
        m.line(V(a.0 + 0.4, z), V(b.0 - 0.4, z), 0.045, 0.06, 0x88b4b8);
    }
    say(
        m,
        V(37.4, 31.),
        CAM,
        [0., 1.5, 0.05],
        "POOL CLOSED",
        0.03,
        0xffa090,
    );
    part(m, V(37.4, 31.), CAM, [0., 1.5, 0.], [2.3, 0.5, 0.06], INK);
    part(
        m,
        V(37.4, 31.),
        CAM,
        [0., 0.7, 0.],
        [0.07, 1.4, 0.05],
        STEEL,
    );
    trolley(m, V(46.8, 36.4), V(1., 0.4).unit());
    motel_sign(m, V(37., 12.2));
    // Party lights over the used cars.
    let row = [V(-54.6, 12.2), V(-45.2, 12.2), V(-36., 12.2)];
    let back = [V(-54.6, 25.), V(-45.2, 25.), V(-36., 25.)];
    for q in row.into_iter().chain(back) {
        part(m, q, E, [0., 2., 0.], [0.1, 4., 0.1], RUST);
    }
    for i in 0..3 {
        festoon(m, row[i], back[i]);
        if i < 2 {
            festoon(m, row[i], row[i + 1]);
            festoon(m, back[i], back[i + 1]);
        }
    }
    car_sign(m, V(-45., 11.5));
    // Soap and arrows where cars queue for the wash.
    slab(m, V(-52., 31.), V(-37., 40.), 0.02, 0x6a7078);
    for i in 0..4 {
        let x = -50. + i as f32 * 3.6;
        m.line(V(x, 35.5), V(x + 2., 35.5), 0.028, 0.3, 0xd2d0c0);
        for s in [-1., 1.] {
            m.line(
                V(x + 2.1, 35.5),
                V(x + 1.3, 35.5 + s * 0.8),
                0.03,
                0.26,
                0xd2d0c0,
            );
        }
        m.drum(
            V(x + 1., 32.6 + (i % 2) as f32 * 5.4),
            0.022,
            0.004,
            0.7,
            0xa8b4bc,
            20,
        );
    }
}
/// Everything past the line, simple and mostly roofs.
fn skyline(m: &mut Mesh) {
    let walls = [0x975645, 0xbda384, 0x896062, 0x904c39, 0xc49474];
    for i in -8_i32..=8 {
        let n = (i + 8) as usize;
        let x = i as f32 * 12.2;
        let h = 4.8 + (n * 5 % 4) as f32 * 1.3;
        let q = V(x, -60.4);
        shell(m, q, E, [10.8, h, 9.], walls[n % 5], 0xa89a88);
        front(
            m,
            q,
            E,
            9.4,
            (n % 5) as i32,
            0x4a3c40,
            [0x9a6a3c, 0x5c6a78, 0x8a5068][n % 3],
        );
        if h > 6. {
            windows(m, q, E, 10., 1..2, 0xa89a88);
        }
        if n % 2 == 0 {
            awning(
                m,
                q,
                E,
                0.,
                9.,
                2.8,
                [[0x5c2c30, 0x3f5a50, 0x3c4464][n % 3], CREAM],
            );
        }
        bungalow(m, V(x, 68.), n);
        if n % 2 == 0 {
            models::tree(m, V(x + 6.1, 65.), 1.4 + 0.3 * (x * 0.7).sin());
        }
    }
    for i in -3_i32..=3 {
        let z = i as f32 * 14. - 1.;
        if z.abs() < 9. {
            continue;
        }
        let n = (i + 3) as usize;
        let q = V(81.5, z);
        let h = 4.6 + (n % 3) as f32 * 1.6;
        shell(m, q, W, [12., h, 9.], walls[(n + 2) % 5], 0xa89a88);
        front(m, q, W, 10.6, (n % 6) as i32, 0x3c3a48, 0x9a7a4c);
        shell(
            m,
            V(-88., z + 5.),
            E,
            [12., 3.2 + (n % 3) as f32 * 0.6, 10.],
            walls[n % 5],
            0xa89a88,
        );
        front(m, V(-88., z + 5.), E, 10., 2, 0x3c3a48, 0x8a5068);
    }
    for (x, z, k) in [
        (-52., -53.4, 0x6a7480),
        (-20., -53.4, 0x7a3a34),
        (12., -56.8, 0x8c7c4c),
        (46., -53.4, 0x4c4460),
        (-60., 53.2, 0x3f5a50),
        (-14., 53.2, 0x9a948a),
        (24., 56., 0x7a3a34),
        (58., 53.2, 0x6a7480),
    ] {
        street::car(m, V(x, z), E, k, 0., false);
    }
    for (x, z) in [
        (-78.6, -40.),
        (-78.6, 22.),
        (78.6, -22.),
        (78.6, 20.),
        (-78.4, 47.),
        (78.4, 47.),
    ] {
        models::tree(m, V(x, z), 1.3);
    }
}
/// Street lamps, power poles and hydrants away from the middle blocks.
const LAMPS: [(f32, f32, f32); 14] = [
    (40., -12.8, 1.),
    (52., 6.7, -1.),
    (61.6, -12.8, 1.),
    (74., 6.7, -1.),
    (34.9, -30., 0.),
    (34.9, 30., 0.),
    (14., -38.4, -1.),
    (14., 40.6, -1.),
    (40., -34.8, -1.),
    (55., -48., -1.),
    (54.4, 26., 0.),
    (43., 42.6, -1.),
    (70.9, -30., 0.),
    (70.9, 32., 0.),
];
fn dressing(m: &mut Mesh) {
    for s in [-1., 1.] {
        for (x, z, side) in LAMPS {
            let q = V(s * x, z);
            let arm = if side == 0. {
                V(-1.4 * s, 0.)
            } else {
                V(0., side * 1.4)
            };
            bar(m, pt(q, 0.), pt(q, 5.4), 0.09, 0.06, 0x4a4c50, 7);
            bar(m, pt(q, 5.4), pt(q + arm, 5.7), 0.05, 0.04, 0x4a4c50, 5);
            part(m, q + arm, E, [0., 5.66, 0.], [0.4, 0.12, 0.6], 0x4a4c50);
            m.glow(|m| part(m, q + arm, E, [0., 5.6, 0.], [0.46, 0.08, 0.7], 0xffc070));
        }
        // Low fences between yards. They are thin, and end before the paths.
        for (a, b) in [(3.4, 4.6), (13.4, 16.2)] {
            for y in [0.35, 0.7] {
                part(
                    m,
                    V(s * (a + b) / 2., 43.),
                    E,
                    [0., y, 0.],
                    [b - a, 0.05, 0.04],
                    CREAM,
                );
            }
        }
        for (x, z) in [(43.5, -13.), (73., 7.4), (35., 41.)] {
            let q = V(s * x, z);
            prop(m, pt(q, 0.), |m| {
                bar(m, pt(q, 0.), pt(q, 0.6), 0.14, 0.13, 0xa88430, 8);
                ball(m, pt(q, 0.64), 0.15, 0xa88430);
            });
        }
        for (x, z) in [
            (52., 1.8),
            (58.2, 1.8),
            (56.8, -5.8),
            (62., -2.2),
            (56.8, -2.2),
            (40.2, -4.6),
            (40.2, -1.4),
        ] {
            prop(m, [s * x, 0., z], |m| cone(m, V(s * x, z)));
        }
        trolley(m, V(s * 60.6, -36.), V(0.4, 1.).unit());
        trolley(m, V(s * 26., 31.), V(1., -0.4).unit());
        trolley(m, V(s * 72., 45.), V(1., 0.4).unit());
    }
}
fn neighbors(m: &mut Mesh) {
    use Act::*;
    let to = |x: f32, z: f32| V(x, z);
    for (x, z, h, f, w, act) in [
        // Outside the Fillmore and the Ogden.
        (-52., -20.2, 0., to(0.4, 1.), PUNK, Wait),
        (-51., -20., 0., to(-0.8, 1.), LEOPARD, Hip),
        (-41.8, -20.2, 0., to(0.2, 1.), LAPELS, Wait),
        (41.6, -20.2, 0., to(0., 1.), PLUM, Hip),
        (42.5, -20.1, 0., to(-0.8, 1.), DENIM, Wait),
        (52.6, -20.2, 0., to(0.2, 1.), PUNK, Wait),
        // Roadies who are not carrying anything.
        (-58.8, -41.4, 0., to(0., 1.), DENIM, Hip),
        (58.5, -41.5, 0., to(-0.3, 1.), PUNK, Wait),
        // Motel balcony, office and court.
        (55.6, 21., 2.95, to(-1., 0.1), ROBE, Hip),
        (55.6, 33.5, 2.95, to(-1., 0.3), DENIM, Wait),
        (55.3, 39., 0., to(-1., 0.2), PLUM, Hip),
        (52.2, 37.8, 0.1, to(0., 1.), LAPELS, Sit),
        (47.6, 29.4, 0., to(-0.3, 1.), LEOPARD, Wait),
        // A salesman and his only customer.
        (-42.9, 17.6, 0., to(1., 0.6), LAPELS, Hip),
        (-42., 18.3, 0., to(-1., -0.4), TWEED, Wait),
        // Benches, stops and corners.
        (58., -15.8, 0., to(0., 1.), TWEED, Doze),
        (-58.4, -15.8, 0., to(0., 1.), PARKA, Doze),
        (45.4, 8.1, 0.62, to(1., 0.), DENIM, Lie),
        (-73.4, 24., 0.1, to(0., 1.), PARKA, Doze),
        (72.2, 17.6, 0., to(0.2, 1.), FUR, Hip),
        (-60.6, -19.4, 0., to(0.4, 1.), FUR, Hip),
        // Chess at midnight, and a neighbor who has called about the noise.
        (-0.9, -41.7, 0., to(0., -1.), TWEED, Wait),
        (0.8, -44.4, 0., to(0., 1.), PARKA, Wait),
        (11.4, 50.2, 0., to(-0.6, 1.), ROBE, Hip),
        (-19.4, 50.2, 0., to(0.4, 1.), ROBE, Wait),
        // Paramedics on a break.
        (-1.2, 31.2, 0., to(0.5, 1.), COP, Wait),
        (0.2, 31.3, 0., to(-0.8, 1.), COP, Hip),
    ] {
        person(m, V(x, z), h, f, w, act, 0.);
    }
}
fn build(m: &mut Mesh, layout: &[Cover]) {
    land(m);
    crime_scene(m);
    covers(m, layout);
    blocks(m, layout);
    for &Cover(p, _, k) in layout {
        if k == 24 && p.1 == 30. {
            vending(m, p, 1.4);
        }
    }
    courts(m);
    furniture(m, true);
    crowd(m, true);
    dressing(m);
    neighbors(m);
    skyline(m);
}
fn live(m: &mut Mesh, lights: &mut Vec<Light>, t: f32) {
    street(m, lights, t, V(37., 12.2), V(-37.4, 28.6));
    for s in [-1., 1.] {
        for (x, z, side) in LAMPS {
            let arm = if side == 0. {
                V(-1.6 * s, 0.)
            } else {
                V(0., side * 1.6)
            };
            lights.push(light(V(s * x, z) + arm, 5.2, 14., 0xffa050, 36.));
        }
    }
    for (x, z, h, reach, k) in [
        (-47., -18.4, 3.6, 13., 0xc070ff),
        (47., -17.4, 3.6, 13., 0xffa060),
        (-59.5, -18.6, 3.2, 8., 0xff78c0),
        (59.5, -18.6, 3.2, 8., 0x70d8ff),
        (38., 14.6, 4.4, 12., 0xff6090),
        (54., 27., 3.4, 12., 0xffb060),
        (-65., 27., 3.4, 12., 0xffa050),
        (-45., 17., 3.8, 13., 0xffc070),
        (45.5, 35., 1.8, 9., 0x50d0d0),
        (0., -43., 3., 9., 0xffc080),
        (73.3, 19., 3.2, 8., 0xffb060),
        (-73.3, 19., 3.2, 8., 0x90ff80),
    ] {
        lights.push(light(V(x, z), h, reach, k, 22.));
    }
    // The paramedics left theirs on.
    let turn = (t * 3.).fract() < 0.5;
    for (s, k) in [(-1., 0xff2430), (1., 0xffe0d0)] {
        let lit = turn == (s < 0.);
        let q = V(s * 0.9, 29.6);
        m.glow(|m| {
            part(
                m,
                q,
                E,
                [0., 2.48, 0.],
                [0.7, 0.14, 0.3],
                if lit { k } else { 0x401418 },
            )
        });
        if lit {
            lights.push(light(q, 3.2, 11., k, 18.));
        }
    }
}
