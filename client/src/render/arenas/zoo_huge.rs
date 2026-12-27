use super::zoo::*;
use super::*;
use crate::render::denver::lettering;
use std::f32::consts::{PI, TAU};
/// The whole zoo. West of the gate live the elephants, flamingos, sea lions,
/// penguins and tigers. East live the bears, giraffes, primates and bison.
pub(super) const SCENE: Scene = Scene {
    focus: V(-6.6, -28.),
    reach: 29.,
    signs: &[],
    build,
    live,
};
const LOOP: V = V(74.6, 50.2);
/// Top of the planted islands, just under their coping.
const DECK: f32 = 1.16;
const LEAF: u32 = 0x7a9a50;

fn build(m: &mut Mesh, layout: &[Cover]) {
    grounds(m, layout);
    let start = m.0.len();
    gate(m);
    wolf::cutaway(m, start);
    let mut stalls = 0;
    roundabout(m);
    for (i, &Cover(p, r, k)) in layout.iter().enumerate() {
        let east = p.0 > 0.;
        let start = m.0.len();
        match (k, (r.0 * 20.).round() as u32) {
            (27, 160) | (25, 80 | 34 | 62) => {}
            (22, 100..) => island(m, p, r),
            (22, 30) if r.1 < 2.5 => feed(m, p, r, east),
            (22, 30) => yard(m, p, r, east),
            (22, 70) => pool(m, p, r, east),
            (22, 48) => crocodile(m, p, east),
            (23, 24) => log(m, p, r),
            (23, 50) => bamboo(m, p, r),
            (24, 80) => goats(m, p, r),
            (24, 36) => lookout(m, p, r),
            (24, 54) => shuttle(m, p, r, east),
            (25, 44) => {
                let names = ["TICKETS", "SNACKS", "ICE CREAM", "TACOS"];
                hut(m, p, r, names[stalls % 4], 0);
                stalls += 1;
            }
            (25, 40) => hut(m, p, r, ["MAPS", "GIFTS", "POPCORN"][i % 3], 1),
            (25, 50) => topiary(m, p, r, east),
            (25, 60) => hut(m, p, r, "TRAIN RIDES", 1),
            (26, 160) => tropics(m, p, r),
            (26, 140) if east => hall(m, p, r, "SAMBURU GRILLE", 0),
            (26, 140) => {
                hall(m, p, r, "BIRD WORLD", 1);
                for x in [-3.6, 3.6] {
                    // Flight cages on the roof.
                    moved(m, p + V(x, 0.), 4.6, |m| tent(m, V(0., 0.), 2.6, 2.8));
                }
            }
            (28, _) if !east => moved(m, p, DECK, |m| pavilion(m, V(0., 0.))),
            (23.., _) => crag(m, p, r, roof_height(k)),
            _ => {}
        }
        // Tall things fade when somebody stands behind them.
        if k > 25 {
            wolf::cutaway(m, start);
        }
    }
    for side in [-1., 1.] {
        exhibits(m, side);
    }
    lions(m);
    garden(m);
    beyond(m);
}
/// Draw something around the origin, then set it down at `by`, raised by `up`.
fn moved(m: &mut Mesh, by: V, up: f32, f: impl FnOnce(&mut Mesh)) {
    let (a, b, c) = (m.0.len(), m.1.len(), m.3.len());
    f(m);
    for v in m.0[a..].chunks_exact_mut(6) {
        v[0] += by.0;
        v[1] += up;
        v[2] += by.1;
    }
    for i in &mut m.1[b..] {
        i.data[3] += by.0;
        i.data[7] += up;
        i.data[11] += by.1;
    }
    for (_, at) in &mut m.3[c..] {
        *at = plus(*at, pt(by, up));
    }
}
fn grounds(m: &mut Mesh, layout: &[Cover]) {
    for i in -13..=13 {
        let x = i as f32 * 8.;
        m.line(V(x, -80.), V(x, 80.), 0., 4., 0x81b457);
    }
    let all = &mut vec![];
    let oval: Vec<_> = (0..=20)
        .map(|i| V(6.8, 0.).rot(TAU * i as f32 / 20.))
        .collect();
    walk(m, all, &oval, 4.2);
    walk(m, all, &[V(-14., -16.4), V(14., -16.4)], 5.6);
    walk(m, all, &[V(0., -7.), V(0., -16.)], 7.4);
    walk(m, all, &[V(-12., -27.6), V(12., -27.6)], 4.4);
    walk(m, all, &[V(-14., 14.2), V(14., 14.2)], 3.4);
    walk(m, all, &[V(0., 6.), V(0., 14.)], 3.4);
    walk(m, all, &[V(-12., 34.), V(12., 34.)], 5.);
    for side in [-1., 1.] {
        let p = |x: f32, z: f32| V(x * side, z);
        for (w, line) in [
            (
                5.,
                &[(10., -28.), (30., -27.), (50., -29.), (74., -20.4)][..],
            ),
            (4.4, &[(12.6, -28.), (12.8, -40.), (13., -49.)]),
            (4.4, &[(52., -28.), (52., -40.), (52., -49.)]),
            (3.6, &[(13., -48.6), (30., -48.8), (74., -49.4)]),
            (
                4.4,
                &[(12., -16.4), (24., -17.6), (44., -17.4), (73., -17.2)],
            ),
            (
                4.4,
                &[(8., 0.), (18., 5.6), (30., 5.), (44., 5.4), (74., 5.)],
            ),
            (
                4.4,
                &[(5., 5.), (11., 15.), (22., 16.4), (36., 17.), (50., 10.)],
            ),
            (4.4, &[(8., 14.), (10.4, 24.), (12.4, 34.), (11., 48.)]),
            (4.6, &[(8., 34.6), (24., 36.8), (44., 36.2), (49., 31.)]),
            (4.2, &[(41.4, -16.), (41., -6.), (42., 6.), (41., 17.)]),
            (4.2, &[(50., 8.), (49.6, 24.), (48.2, 38.), (49., 49.)]),
            (
                4.6,
                &[(74., -49.), (69.6, -30.), (71., 0.), (70., 30.), (73., 49.)],
            ),
            (3.8, &[(8., 47.4), (30., 47.6), (50., 48.), (73., 48.4)]),
            (3., &[(50., 30.), (60., 30.6), (71., 29.)]),
        ] {
            let line: Vec<_> = line.iter().map(|q| p(q.0, q.1)).collect();
            walk(m, all, &line, w);
        }
        for (k, line) in [
            (
                0x1f7f86,
                &[
                    (3., -17.6),
                    (13., -17.),
                    (26., -18.),
                    (44., -18.),
                    (68., -17.6),
                ][..],
            ),
            (
                0xd8642a,
                &[(8.4, 1.), (18., 5.4), (30., 5.), (44., 5.4), (68., 5.)],
            ),
            (
                0xb8425f,
                &[(9.6, 20.), (12., 32.), (24., 36.6), (43., 36.2)],
            ),
            (
                0x6f5bb0,
                &[(14., -27.4), (30., -26.8), (50., -28.6), (66., -23.)],
            ),
        ] {
            let line: Vec<_> = line.iter().map(|q| p(q.0, q.1)).collect();
            trail(m, &line, k);
        }
    }
    medallion(m, V(0., -16.));
    let clear = |q: V, gap: f32| {
        layout
            .iter()
            .all(|&Cover(p, r, _)| (q.0 - p.0).abs() > r.0 + gap || (q.1 - p.1).abs() > r.1 + gap)
    };
    // Lamps and banners stand along the curbs, clear of the cover.
    let mut last = vec![];
    for &(a, b, r, _) in all.iter() {
        let d = (b - a).unit();
        for side in [-1., 1.] {
            let q = a + V(-d.1, d.0) * (side * (r + 0.55));
            let open = q.0.abs() < 75. && q.1.abs() < 50. && clear(q, 0.5);
            if !open || all.iter().any(|w| outside(q, w) < 0.4) {
                continue;
            }
            if last.iter().all(|&o: &V| (o - q).len() > 7.5) {
                match last.len() % 8 {
                    3 => fingerpost(m, q, last.len()),
                    1 | 5 => banner(m, q, PARTY[last.len() / 4 % 6]),
                    _ => lamp(m, q),
                }
                last.push(q);
            }
        }
    }
    plant(m, all, layout, V(75.6, 51.), 10400);
}
/// Raised planting with a wall of laid sandstone around it.
fn island(m: &mut Mesh, p: V, r: V) {
    let east = p.0 > 0.;
    let top = match (p.0.abs() as u32, p.1 as i32) {
        (0, 19) => 0x5a4030,
        (55, _) => [0xb7a873, 0xc9b07a][usize::from(east)],
        (34, 27) => [0xe3ddcf, 0x629740][usize::from(east)],
        (60, 20) => [0xe8eef0, SAND][usize::from(east)],
        (58, 40) => [0x629740, 0xb9ab76][usize::from(east)],
        _ => [SAND, 0xc9a878][usize::from(east)],
    };
    m.bx(
        pt(p, DECK / 2.),
        [r.0 * 2. - 0.4, DECK, r.1 * 2. - 0.4],
        top,
    );
    let mut n = 0;
    for (d, half, out) in [(V(1., 0.), r.0, r.1), (V(0., 1.), r.1 - 0.66, r.0)] {
        let count = (half * 2. / 1.5).round();
        for i in 0..count as usize {
            for side in [-1., 1.] {
                n += 7;
                let l = half * 2. / count;
                let along = d * (l * (i as f32 + 0.5) - half);
                let q = p + along + V(d.1, d.0) * (side * (out - 0.33));
                let h = 1.2 - 0.05 * (n % 3) as f32;
                m.oriented(pt(q, h / 2.), [l - 0.03, h, 0.66], STRATA[n % 6], d);
            }
        }
    }
}
/// Rock of any size, planted on top once it is out of reach.
fn crag(m: &mut Mesh, p: V, r: V, h: f32) {
    rock(m, p, 0., r, h, 0.05 + h * 0.012, p.0 * 0.17 + p.1);
    tufts(m, p, h, r.1 * 0.7, 6, p.0);
    if h > 4. {
        for i in 0..4 {
            let v = V(r.0 * 0.5, 0.).rot(i as f32 * 1.7 + p.0);
            let q = p + V(v.0, v.1 * r.1 / r.0);
            let look = Look {
                cut: true,
                ..Look::of(LEAF)
            };
            m.model(Model::SHRUB, Pose::stand(q, h, V(1., 0.)).grow(1.6), look);
        }
    }
}
fn water(m: &mut Mesh, q: V, r: V) {
    disc(m, q, 0.012, r + V(0.5, 0.45), CURB, 40);
    disc(m, q, 0.02, r, SHALLOW, 40);
    disc(m, q, 0.028, r - V(0.5, 0.45), POND, 40);
}
fn reeds(m: &mut Mesh, q: V) {
    m.rigid(pt(q, 0.), |m| {
        for j in 0..6 {
            let w = V(0.3, 0.).rot(j as f32 * 1.1);
            let top = pt(q + w * 1.5, 1.1 + 0.2 * (j as f32).sin());
            models::tuft(
                m,
                q + w,
                0.,
                top[1] * 0.77,
                0.27,
                [0x629740, 0x81974a, 0x91bb58],
            );
            rod(m, pt(q + w, 0.), top, 0.04, 0.02, 0x629740, 4);
            rod(m, top, plus(top, [0., 0.25, 0.]), 0.06, 0.06, 0x6a4326, 5);
        }
    });
}
fn tiger(t: &mut Toy) {
    let (k, pale) = (0xe9872b, 0xfff0d8);
    t.legs(0.62, 0.2, 0.85, 0.12, k);
    t.limb([-0.8, 0.98, 0.], [0.75, 1., 0.], 0.34, 0.37, k);
    t.ball([-0.78, 0.98, 0.], [0.22, 0.34, 0.33], k);
    t.ball([0.78, 1.04, 0.], [0.28, 0.38, 0.35], k);
    for i in 0..7 {
        let x = i as f32 * 0.22 - 0.72;
        t.limb([x, 1., 0.], [x + 0.07, 1.02, 0.], 0.375, 0.375, INK);
    }
    t.ball([1.16, 1.32, 0.], [0.32, 0.3, 0.3], k);
    t.ball([1.4, 1.22, 0.], [0.17, 0.14, 0.18], pale);
    t.ball([1.56, 1.27, 0.], [0.05, 0.05, 0.07], INK);
    for z in [-1., 1.] {
        t.ball([1.12, 1.6, 0.22 * z], [0.06, 0.1, 0.1], k);
        t.limb(
            [1.05, 1.62, 0.08 * z],
            [1.2, 1.6, 0.09 * z],
            0.03,
            0.03,
            INK,
        );
    }
    t.eyes(1.42, 1.4, 0.13, 0.04);
    t.limb([-0.95, 1.05, 0.], [-1.5, 0.7, 0.], 0.07, 0.06, k);
    t.limb([-1.5, 0.7, 0.], [-1.75, 1., 0.], 0.06, 0.05, INK);
}

/// Animals, water and plants on the islands. `side` is -1 west, 1 east.
fn exhibits(m: &mut Mesh, side: f32) {
    let east = side > 0.;
    let at = |x: f32, z: f32| V(x * side, z);
    moved(m, at(34., -38.), DECK, |m| {
        if east { bears(m) } else { elephants(m) }
    });
    moved(m, at(62., -40.), DECK, |m| {
        if east {
            for (x, z, y, a, s) in [
                (-3.4, 1.2, 2.4, 2.3, 1.3),
                (1.6, -2.6, 3.2, 2., 1.5),
                (-1.6, -4., 3.2, 2.8, 1.2),
                (1.6, 2.6, 0., 2.5, 1.4),
                (4., 0.8, 0., 1.7, 1.2),
                (-0.6, 4.4, 0., 3., 0.9),
            ] {
                let y = if y > 0. { y - DECK } else { 0. };
                put(m, V(x, z), y, a, s, goat);
            }
            for (x, z, h) in [(4.6, -5.6, 5.), (-4.8, -5., 4.2), (4.8, 4.4, 2.8)] {
                pine(m, V(x, z), h);
            }
            tufts(m, V(0., 2.), 0., 5., 26, 1.);
            board(m, V(0., 6.4), 1.05, "BIGHORNS", 0.1, 0x35563a);
        } else {
            water(m, V(-1.4, 3.2), V(2.8, 1.5));
            put(m, V(0.6, 0.6), 0., 2.6, 1.2, rhino);
            put(m, V(-4., 0.2), 0., 2., 1.1, rhino);
            put(m, V(4., 4.8), 0., 2.9, 0.7, rhino);
            for (x, z, h) in [(-4.8, -5.4, 5.2), (4.9, -5.6, 5.8), (-5., 4.8, 4.)] {
                palm(m, V(x, z), h);
            }
            board(m, V(0., 6.4), 1.05, "RHINOS", 0.1, 0x7a3b1e);
        }
    });
    moved(m, at(55., -6.), DECK, |m| {
        if east { savanna(m) } else { flamingos(m) }
    });
    moved(m, at(34., 27.), DECK, |m| {
        if east { primates(m) } else { sea_lions(m) }
    });
    moved(m, at(60., 20.), DECK, |m| {
        if east {
            for (x, z, a, s) in [
                (-3.4, 0.6, 2.3, 1.15),
                (1., 2.2, 2.8, 1.),
                (-1.6, 4., 1.8, 0.7),
            ] {
                put(m, V(x, z), 0., a, s, camel);
            }
            palm(m, V(5.6, 3.8), 4.6);
            palm(m, V(-5.8, -4.6), 5.4);
            water(m, V(3.8, 1.4), V(1.7, 1.2));
            board(m, V(-2., 5.4), 1.05, "CAMELS", 0.1, 0xa8482a);
        } else {
            water(m, V(1.6, 1.4), V(4., 2.6));
            for i in 0..16 {
                let u = i as f32;
                let v = V(1., 0.).rot(u * 1.13 + 2.6) * (1. + 0.12 * (u * 2.).sin());
                let q = V(1.4 + v.0 * 4.6, 1.2 + v.1 * 3.2);
                put(m, q, 0.02, 2.2 + (u * 1.7).sin(), 0.95, penguin);
            }
            for (x, y) in [(-4., 2.4), (-2.4, 2.4)] {
                put(m, V(x, -3.), y - DECK, 2., 1., penguin);
            }
            board(m, V(-1., 5.4), 1.05, "PENGUINS", 0.1, 0x23538a);
        }
    });
    moved(m, at(58., 40.), DECK, |m| {
        tufts(m, V(2.8, 0.2), 0., 3.6, 22, side);
        if east {
            for (x, z, a, s) in [
                (0.4, 0.4, 2.4, 1.1),
                (4.6, -1., 2.9, 1.2),
                (3.6, 2.4, 2., 0.65),
            ] {
                put(m, V(x, z), 0., a, s, |t| bison(t, 0x4a3022, 0x7a5232));
            }
            board(m, V(-3., 4.), 1.05, "BISON", 0.1, 0x7a3b1e);
        } else {
            water(m, V(-4., 1.4), V(2.8, 1.5));
            put(m, V(1.2, 1.2), 0., 2.3, 1.25, tiger);
            put(m, V(4., -1.6), 2.4 - DECK, 1.9, 1.2, tiger);
            put(m, V(5., 2.2), 0., 2.8, 0.7, tiger);
            bamboo(m, V(-4.6, -3.2), V(2.4, 0.6));
            board(m, V(3., 4.), 1.05, "THE EDGE", 0.1, 0xb4551e);
        }
    });
}
fn elephants(m: &mut Mesh) {
    // Toyota Elephant Passage: bathing pool, calves and the tiled house.
    water(m, V(4.4, 4.8), V(5.6, 1.9));
    for (q, a, s, k, trunk) in ELEPHANTS {
        put(m, q, -0.02, a, s, |t| elephant(t, k, trunk));
    }
    for (x, z, h) in [
        (-13., -6.8, 5.6),
        (12.8, -7., 6.),
        (-12.8, 6.4, 4.6),
        (13., 1., 5.),
    ] {
        palm(m, V(x, z), h);
    }
    for i in 0..5 {
        reeds(m, V(1. + i as f32 * 1.7, 6.9));
    }
    board(m, V(-5.6, 7.4), 1.3, "ELEPHANT PASSAGE", 0.12, 0x7a3b1e);
}
/// The first two swing their trunks, so `live` draws those.
const ELEPHANTS: [(V, f32, f32, u32, bool); 4] = [
    (V(-3., 2.4), 2.6, 1.25, GREY, false),
    (V(5., 4.6), 2.3, 1.1, 0x85858f, false),
    (V(-6.4, 5.2), 2.4, 0.6, 0xa0a0a6, true),
    (V(-11., 2.2), 2.9, 1.15, GREY, true),
];
fn bears(m: &mut Mesh) {
    // Bear Mountain: banded cliffs with a stream falling to the pool.
    let start = m.0.len();
    for i in 0..7 {
        let x = i as f32 * 0.26 - 0.8;
        let k = [0xc2f9ff, 0xf4fbff, SHALLOW][i % 3];
        let sway = 0.12 * (i as f32 * 2.1).sin();
        m.bx([x, 3.4, -0.85 + sway], [0.28, 6.8, 0.26], k);
        dot(m, [x, 0.08, -0.5 + sway], [0.3, 0.16, 0.26], 0xf4fbff);
    }
    wolf::cutaway(m, start);
    m.bx([0., 0.02, 0.5], [1.6, 0.06, 2.2], SHALLOW);
    water(m, V(0.6, 3.6), V(3., 2.2));
    for (x, z, y, a, s, k, up) in [
        (-9.6, 3., 0., 2.3, 1.3, FUR, false),
        (9.6, 4.2, 0., 2.2, 1.3, 0x8a5a34, true),
        (-5.4, 1.4, 2.4 - DECK, 1.8, 1.05, 0x31292a, false),
        (-7., 5.6, 0., 2.7, 0.65, 0x8a5a34, false),
        (6.4, 2.4, 1.7 - DECK, 2.6, 1., 0x5d3a22, false),
    ] {
        put(m, V(x, z), y, a, s, |t| bear(t, k, up));
    }
    for (x, z, h) in [
        (-13., -7., 6.),
        (13.2, -7., 6.6),
        (13., 2.4, 4.),
        (-13., 5.8, 3.),
    ] {
        pine(m, V(x, z), h);
    }
    board(m, V(-4., 7.4), 1.3, "BEAR MOUNTAIN", 0.12, 0x35563a);
}
fn savanna(m: &mut Mesh) {
    for (x, z, a, s, g) in [
        (-3., -3., 2.4, 1.05, 0.),
        (2.6, 0.6, 2.8, 1.15, 0.4),
        (-7., 1., 2., 0.75, 0.),
        (8.6, 3., 2.5, 1.05, 0.),
    ] {
        put(m, V(x, z), 0., a, s, |t| giraffe(t, g));
    }
    for (x, z, a) in [
        (-2.6, 4., 2.3),
        (4.4, 4.8, 2.8),
        (-9., 4.6, 1.9),
        (1., -5.6, 2.6),
    ] {
        put(m, V(x, z), 0., a, 1., zebra);
    }
    for (x, z, h) in [(-10.4, -1.8, 4.6), (10.4, -6.2, 5.4), (3.6, -6.6, 5.)] {
        acacia(m, V(x, z), h);
    }
    tufts(m, V(0., 0.), 0., 7.4, 60, 0.);
    board(m, V(-4., 7.4), 1.05, "GIRAFFES", 0.1, 0xa8482a);
}
fn flamingos(m: &mut Mesh) {
    water(m, V(0., 1.), V(10.6, 5.8));
    disc(m, V(1.4, 0.6), 0.04, V(2.6, 1.3), 0x81b457, 30);
    for i in 0..20 {
        let u = i as f32;
        let v = V(1., 0.).rot(u * 2.4) * ((u + 2.) / 22.).sqrt();
        let q = V(v.0 * 9., 1. + v.1 * 4.8);
        put(m, q, 0.02, 2.2 + 1.4 * (u * 1.7).sin(), 1.1, |t| {
            flamingo(t, i % 3 == 1)
        });
    }
    for i in 0..12 {
        let v = V(1., 0.).rot(i as f32 * TAU / 12.);
        reeds(m, V(v.0 * 11., 1. + v.1 * 6.1));
    }
    board(m, V(4., 7.4), 1.05, "FLAMINGOS", 0.1, 0xc2456c);
}
fn primates(m: &mut Mesh) {
    // Primate Panorama's great mesh tents, light enough to see through.
    for x in [-5.7, 5.7] {
        tent(m, V(x, -0.2), 5.6, 5.4);
    }
    for (x, z, y, a, s) in [
        (-7.6, 1.4, 0., 2.2, 1.2),
        (-3.6, -2.4, 1.7 - DECK, 2.6, 1.),
        (-5.4, 3.6, 0., 1.8, 0.6),
        (3.4, 2.4, 0., 2.4, 1.15),
        (6.6, 1.6, 2.4 - DECK, 2., 1.),
    ] {
        put(m, V(x, z), y, a, s, gorilla);
    }
    climber(m, 3.6, -2.6);
    climber(m, -8., -2.);
    tufts(m, V(0., 0.), 0., 6., 34, 2.);
    board(m, V(-3., 5.9), 1.05, "PRIMATES", 0.1, 0x35563a);
}
fn sea_lions(m: &mut Mesh) {
    water(m, V(0., 0.), V(11., 5.4));
    for (x, z, y, a, s, k) in [
        (4.6, -2.6, 1.7 - DECK, 2.3, 1.3, 0x5c4a3e),
        (3., -2.2, 1.7 - DECK, 2.8, 1., 0x7a6350),
        (-6.6, 1.6, 2.4 - DECK, 2., 1.3, 0x4a3c34),
        (0., 1.6, -0.25, 2.6, 1.2, 0x5c4a3e),
        (-1.8, -2., -0.25, 1.8, 1.1, 0x7a6350),
        (8., 2.4, -0.25, 2.4, 1.1, 0x4a3c34),
    ] {
        put(m, V(x, z), y, a, s, |t| seal(t, k));
    }
    // Beach balls.
    for (x, z, k) in [(1.6, 3., 0xe8503a), (-4., -3.4, 0xffb52e)] {
        toy(m, V(x, z), 0.25, 0., 1.).ball([0.; 3], [0.34; 3], k);
        toy(m, V(x, z), 0.25, 0., 1.).ball([0.; 3], [0.35, 0.12, 0.35], IVORY);
    }
    board(m, V(3., 5.9), 1.05, "SEA LIONS", 0.1, 0x23538a);
}
fn lions(m: &mut Mesh) {
    moved(m, V(0., -36.4), DECK, |m| {
        for (x, z, y, a, s, mane, lying) in [
            (-2.4, -1.3, 3.2 - DECK, 2., 1.35, true, true),
            (0.6, -0.8, 3.2 - DECK, 2.6, 1.2, false, true),
            (-6.6, 1.4, 0., 2.3, 1.3, true, false),
            (5.4, 2., 0., 2.7, 1.2, false, false),
            (7., 3.4, 0., 2.1, 0.65, false, false),
            (4., 3.6, 0., 2.9, 0.6, false, false),
        ] {
            put(m, V(x, z), y, a, s, |t| lion(t, mane, lying));
        }
        acacia(m, V(-8.2, -3.4), 4.8);
        acacia(m, V(8.4, -3.), 5.4);
        tufts(m, V(0., 1.6), 0., 4., 20, 0.);
        board(m, V(0., 4.9), 1.05, "PREDATOR RIDGE", 0.11, 0xa8482a);
    });
}
fn garden(m: &mut Mesh) {
    moved(m, V(0., 19.), DECK, |m| {
        for i in 0..44 {
            // Bands of color around the tree.
            let r = [4.2, 3.2, 2.2][i % 3];
            let v = V(r, 0.).rot(i as f32 * TAU / 44. * 3.);
            let bloom = [0xffb52e, 0xff5a4a, 0xf47fa4][i % 3];
            shrub(m, V(v.0, v.1 * 0.5), 0., 1.2, bloom);
        }
        models::tree(m, V(0., 0.), 1.2);
    });
    // Peacocks wander wherever they like here.
    for (x, z, a) in [
        (-7.4, 18., 2.),
        (7.6, 24.6, 2.5),
        (-24., 12.4, 2.2),
        (42.6, 13.6, 1.8),
        (-56., 31.8, 2.4),
    ] {
        put(m, V(x, z), 0.02, a, 1.1, peacock);
    }
}

/// Long zoo building: bays of tall windows between piers, and a name in front.
fn hall(m: &mut Mesh, p: V, r: V, name: &str, style: usize) {
    let (w, d) = (r.0 * 2., r.1 * 2.);
    let (wall, trim, cloth) = [
        (0xd99a4e, 0x8e3b24, 0xe8503a),
        (0x2f8f94, IVORY, 0xffb52e),
        (0xe6cfa6, 0x9b7a5c, 0x1f9aa8),
    ][style];
    m.bx(pt(p, 2.1), [w - 0.4, 4.2, d - 0.4], wall);
    m.bx(pt(p, 0.3), [w, 0.6, d], 0x9b7a5c);
    m.bx(pt(p, 4.34), [w, 0.36, d], trim);
    m.bx(pt(p, 4.56), [w - 0.5, 0.1, d - 0.5], 0xb9ad98);
    let bays = (r.0 as i32) - 1;
    let step = (w - 0.7) / (2 * bays) as f32;
    for i in 0..=2 * bays {
        let x = i as f32 * step - r.0 + 0.35;
        let q = p + V(x, r.1 - 0.12);
        m.bx(pt(q, 2.1), [0.34, 4.1, 0.24], trim);
        if i == 2 * bays {
            break;
        }
        let c = q + V(step / 2., -0.06);
        let door = i == bays || i + 1 == bays;
        let (y, h) = if door { (1.5, 2.3) } else { (1.75, 1.7) };
        m.bx(pt(c, y), [step - 0.5, h, 0.1], 0x254458);
        for x in [-0.25, 0.25] {
            m.bx(pt(c + V(x * step, 0.06), y), [0.06, h, 0.05], IVORY);
        }
        m.bx(
            pt(c + V(0., 0.1), y - h / 2.),
            [step - 0.4, 0.1, 0.24],
            IVORY,
        );
        // Striped awnings.
        for j in 0..4 {
            let a = c.0 - step * 0.42 + j as f32 * step * 0.21;
            let b = a + step * 0.21;
            let z = c.1 + 0.08;
            let k = [cloth, IVORY][j % 2];
            m.quad(
                [
                    [a, 3.05, z],
                    [b, 3.05, z],
                    [b, 2.72, z + 0.5],
                    [a, 2.72, z + 0.5],
                ],
                k,
                1.,
            );
        }
    }
    for i in 0..3 {
        // The west wall, seen from the left.
        let q = p + V(-r.0 + 0.16, (i as f32 - 1.) * d * 0.29);
        m.bx(pt(q, 2.), [0.12, 2., d * 0.18], 0x254458);
        m.bx(pt(q, 3.1), [0.2, 0.16, d * 0.22], trim);
        m.bx(pt(q, 0.95), [0.24, 0.12, d * 0.22], trim);
    }
    if style == 0 {
        // Kitchen vents, a skylight and a thatched lookout.
        for x in [-4.6, -3., 4.2] {
            m.bx(pt(p + V(x, -0.8), 5.), [1.1, 0.8, 1.1], 0x91959c);
            rod(
                m,
                pt(p + V(x, 0.9), 4.6),
                pt(p + V(x, 0.9), 5.5),
                0.2,
                0.26,
                0x83949b,
                8,
            );
        }
        for i in 0..5 {
            let u = i as f32;
            let a = pt(p, 5.3 + u * 0.36);
            let b = pt(p, 5.8 + u * 0.36);
            rod(
                m,
                a,
                b,
                1.9 - u * 0.36,
                1.45 - u * 0.36,
                [0xc99a4a, 0xb98638][i % 2],
                14,
            );
        }
        for i in 0..6 {
            let v = V(1.4, 0.).rot(i as f32 * TAU / 6.);
            rod(m, pt(p + v, 4.6), pt(p + v, 5.5), 0.09, 0.09, TIMBER, 6);
        }
    }
    let size = 0.12;
    let len = name.len() as f32 * 6. * size + 0.5;
    let f = p + V(0., r.1 + 0.04);
    m.bx(pt(f, 5.1), [len, 1.5, 0.14], TEAL);
    m.bx(pt(f, 5.9), [len + 0.2, 0.1, 0.24], 0xffb52e);
    lettering(m, [f.0, 5.1, f.1 + 0.1], V(1., 0.), name, size, IVORY);
}
/// Tropical Discovery, the rain forest under glass pyramids.
fn tropics(m: &mut Mesh, p: V, r: V) {
    hall(m, p, r, "TROPICAL DISCOVERY", 2);
    for (x, half, h) in [(0., 2.8, 4.4), (-5.2, 2.1, 3.), (5.2, 2.1, 3.)] {
        let c = p + V(x, 0.);
        m.bx(pt(c, 4.75), [half * 2. + 0.2, 0.3, half * 2. + 0.2], IVORY);
        let at = |i: usize, u: f32, v: f32| {
            // Across a face and up it, for each of the four sides.
            let q = V((v * 2. - 1.) * half * (1. - u), half * (1. - u));
            pt(c + q.rot(i as f32 * PI / 2.), 4.9 + h * u)
        };
        for i in 0..4 {
            for a in 0..5 {
                let (u, u1) = (a as f32 / 5., (a + 1) as f32 / 5.);
                for b in 0..5 {
                    let (v, v1) = (b as f32 / 5., (b + 1) as f32 / 5.);
                    let k = [0x8fd3df, 0x6fbccd, 0xa9e2e6, 0x79c4a8][(a * 3 + b * 2 + i) % 4];
                    m.quad(
                        [at(i, u, v), at(i, u, v1), at(i, u1, v1), at(i, u1, v)],
                        k,
                        1.,
                    );
                }
                rod(m, at(i, u, 0.), at(i, u, 1.), 0.045, 0.045, IVORY, 4);
            }
            for b in 0..5 {
                let v = b as f32 / 5.;
                let r = if b == 0 { 0.1 } else { 0.04 };
                rod(m, at(i, 0., v), at(i, 1., v), r, r * 0.6, IVORY, 4);
            }
        }
    }
}

/// Railroad, the avenue to the north, Duck Lake to the south, groves between.
fn beyond(m: &mut Mesh) {
    railroad(m, LOOP, 310);
    for side in [-1., 1.] {
        rail(m, V(-77.4, 52.8 * side), V(77.4, 52.8 * side), 1.);
        rail(m, V(77.6 * side, -52.8), V(77.6 * side, 52.8), 1.);
        for i in 0..26 {
            let x = i as f32 * 6. - 75.;
            let bloom = [0xffb52e, 0xff5a4a, 0xf4f0ff, 0xd04ae0][i % 4];
            shrub(m, V(x, 52.2 * side), 0., 1.4, bloom);
        }
    }
    for i in 0..2600 {
        // Meadow blades and flowers beyond the fence.
        let at = |k: f64| (i as f64 * k).fract() as f32 * 2. - 1.;
        let q = V(at(0.754_877_67) * 100., at(0.569_840_29) * 76.);
        if q.0.abs() > 78. || q.1.abs() > 53. {
            let k = [0xadcd62, 0x629740, 0x81b457, 0xf4d03f][i % 4];
            m.line(q, q + V(0.3, 0.12), 0.012, 0.13, k);
        }
    }
    // East 23rd Avenue, with the visitors' cars.
    m.bx([0., 0.01, -65.], [230., 0.03, 9.], 0x454853);
    m.bx([0., 0.03, -59.6], [230., 0.1, 1.6], 0xcfc6b4);
    for i in -26..=26 {
        m.line(
            V(i as f32 * 4., -65.),
            V(i as f32 * 4. + 1.8, -65.),
            0.04,
            0.12,
            GOLD,
        );
    }
    for i in 0..15 {
        let x = i as f32 * 12. - 84. + 2. * (i as f32 * 2.).sin();
        let k = [0xb9c2c8, 0x23486c, 0x8e2320, 0xf0a51e, 0x35564a, 0xd9d2c0][i * 5 % 6];
        street::car(m, V(x, -62.), V(1., 0.), k, 0., false);
    }
    // Duck Lake and its island of birds.
    water(m, V(12., 69.), V(46., 10.));
    disc(m, V(20., 68.), 0.05, V(7., 3.4), 0x81b457, 40);
    for (x, z) in [(16., 67.6), (20.6, 69.), (24.4, 67.)] {
        models::tree(m, V(x, z), 1.3);
    }
    for i in 0..24 {
        let u = i as f32;
        let v = V(1., 0.).rot(PI + u * PI / 23.);
        reeds(m, V(12. + v.0 * 46.2, 69. + v.1 * 10.2));
        if i % 2 == 0 {
            // Geese, as everywhere in City Park.
            let q = V(u * 3.2 - 24., 63. + 1.8 * (u * 1.9).sin());
            put(m, q, 0.03, u * 1.3, 0.8, goose);
        }
    }
    for (x, z, a, k) in [
        (-52., 60., 0.3, 0xd9362b),
        (-46., 63., 1., 0x2f7fb8),
        (-60., 65., 0.7, 0xe8903a),
        (84., 20., 0.5, 0xd9362b),
        (-84., 12., 0.9, 0x2f7fb8),
        (-86., -20., 0.2, 0xe8903a),
    ] {
        rug(m, V(x, z), a, k);
    }
    // Groves. Pines are cheap, so they fill in between the detailed trees.
    for i in 0..190 {
        let u = i as f32;
        let (a, b) = ((u * 0.618).fract(), (u * 0.377).fract());
        let q = match i % 5 {
            0 | 1 => V(81.6 + a * 16., b * 130. - 60.),
            2 | 3 => V(-81.6 - a * 16., b * 130. - 60.),
            _ => V(
                a * 200. - 100.,
                if i % 2 == 0 {
                    -72. - b * 7.
                } else {
                    62. + b * 14.
                },
            ),
        };
        let lake = V((q.0 - 12.) / 48., (q.1 - 69.) / 12.).len() < 1.;
        if lake || (-71. ..-58.).contains(&q.1) {
            continue;
        }
        match i % 7 {
            0 | 3 => models::tree(m, q, 1.5 + b * 0.7),
            1 | 5 => pine(m, q, 4. + a * 3.6),
            2 => shrub(m, q, 0., 2.6, PARTY[i % 6]),
            4 => rock(m, q, 0., V(1.3, 1.), 0.8, 0.16, u),
            _ => tufts(m, q, 0., 2.6, 9, u),
        }
    }
}
fn goose(t: &mut Toy) {
    t.n = 6;
    t.ball([0., 0.32, 0.], [0.5, 0.26, 0.28], 0x8a7762);
    t.ball([-0.42, 0.36, 0.], [0.2, 0.1, 0.14], IVORY);
    t.limb([0.36, 0.4, 0.], [0.52, 0.95, 0.], 0.1, 0.07, INK);
    t.limb([0.48, 0.96, 0.], [0.78, 0.92, 0.], 0.1, 0.03, INK);
    t.ball([0.52, 0.88, 0.], [0.07, 0.07, 0.1], IVORY);
}

fn live(m: &mut Mesh, _lights: &mut Vec<Light>, t: f32) {
    carousel(m, t * 0.35);
    train(m, t * 0.0095 + 0.108, LOOP);
    for (i, (q, turn, s, k, _)) in ELEPHANTS.into_iter().take(2).enumerate() {
        put(m, V(-34., -38.) + q, DECK - 0.02, turn, s, |e| {
            e.n = 5;
            nose(e, k, (t * 1.1 + i as f32 * 2.).sin());
        });
    }
}
#[test]
fn huge_zoo_is_light_enough() {
    let mut m = Mesh::default();
    live(&mut m, &mut vec![], 1.);
    let moving = m.0.len() / 18;
    m.clear();
    m.2 = Finish::Scenery;
    build(
        &mut m,
        &State {
            level: Level::Zoo,
            hill: true,
            ..State::default()
        }
        .plan()
        .0,
    );
    let (still, models) = (m.0.len() / 18, m.1.len());
    println!("{moving} moving, {still} still, {models} models");
    assert!(moving <= 2000 && still < 300_000, "{moving} {still}");
}
