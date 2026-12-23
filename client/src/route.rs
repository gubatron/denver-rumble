// The way through Denver, shown before every stage of the campaign.
// Traced from docs/campaign-map.png. Map data © OpenStreetMap contributors.
use rumble_sim::*;
use std::fmt::Write;

/// Stages in campaign order, and the side of the dot their name goes on:
/// right, left, above or below.
const STOPS: [(V, u8); CAMPAIGN.len()] = [
    (V(78.0, 735.0), 2),
    (V(442.0, 467.0), 1),
    (V(516.0, 345.0), 1),
    (V(590.1, 471.1), 3),
    (V(609.5, 424.5), 1),
    (V(630.9, 425.5), 3),
    (V(651.8, 417.3), 0),
    (V(635.1, 446.3), 1),
    (V(654.5, 456.1), 0),
    (V(660.8, 482.8), 0),
    (V(711.3, 607.7), 0),
    (V(723.5, 501.8), 0),
    (V(772.5, 472.1), 3),
    (V(758.1, 448.5), 1),
    (V(773.3, 436.5), 2),
    (V(1506.0, 144.0), 1),
    (V(1513.0, 89.0), 1),
];
const ROADS: &str = "M667 -899 667 1 667 61 682 161 678 251 663 306 663 361 628 389 609 410 592 429 583 449 586 461 593 470 593 486 590 501 596 524 607 540 625 558 635 581 647 596 663 606 690 636 735 666 790 673 820 701 850 771 884 843 1268 1657 M-776 877 0 421 85 371 140 363 228 351 M170 506 222 456 248 401 248 343 300 319 440 308 500 319 660 334 930 341 1160 368 1300 429 1370 473 1520 473 1610 479 1712 473 2610 420 M110 -826 465 1 495 71 540 126 650 166 720 171 820 279 865 286 920 341 M1450 -719 910 1 790 161 705 186 600 236 520 266 440 308 M-891 492 0 619 70 629 125 541 170 506 M88 521 100 536 115 581 115 631 128 731 145 791 195 843 819 1492 M-708 1020 175 843 260 826 320 778 545 781 M123 526 632 524 M1100 383 1105 521 1097 571 1095 701 1085 736 1020 781 925 841 164 1322 M908 -816 1285 1 1315 66 1317 161 1335 196 1380 209 1398 251 1396 501 1372 581 1372 671 1390 761 1391 843 1402 1743 M1505 144 1270 143 1225 161 1208 201 1206 291 1198 351 1185 375";
const COLFAX: &str = "M170 506 215 481 260 473 1338 473";
const PLATTE: &str = "M1767 -190 888 1 865 6 830 36 802 61 798 96 775 131 768 181 766 219 745 221 748 251 720 286 700 316 695 351 675 386 650 389 640 396 628 403 620 409 614 421 602 431 593 440 591 459 584 476 587 491 588 511 591 529 601 537 609 540 624 556 629 569 638 591 647 606 654 620 652 636 630 676 640 711 620 756 595 791 587 843 450 1733";
const CREEK: &str = "M612 428 629 444 632 461 639 479 660 514 671 525 691 545 714 555 726 565 749 559 764 564 781 584 793 593 806 596 822 603 890 656 915 686 925 713 960 741 990 756 1020 786 1045 829";
/// Towns and roads, for whoever knows the area.
const AREAS: [(&str, f32, f32); 9] = [
    ("GOLDEN", 80., 415.),
    ("LAKEWOOD", 337., 608.),
    ("ARVADA", 390., 240.),
    ("COMMERCE CITY", 862., 204.),
    ("AURORA", 1118., 555.),
    ("I-70", 188., 440.),
    ("I-25", 745., 731.),
    ("COLFAX AVE", 1064., 441.),
    ("PEÑA BLVD", 1186., 229.),
];
/// Size of the picture. The camera decides which part of the map fills it.
const FRAME: V = V(1000., 800.);

/// Where the camera looks and how close it is.
#[derive(Clone, Copy)]
struct View(V, f32);
impl View {
    /// The closest view with all these places in it.
    fn of(spots: &[V]) -> Self {
        let far = |f: fn(f32, f32) -> f32, start: f32| {
            spots
                .iter()
                .fold(V(start, start), |a, p| V(f(a.0, p.0), f(a.1, p.1)))
        };
        let (low, high) = (far(f32::min, f32::MAX), far(f32::max, f32::MIN));
        let size = high - low;
        let zoom = (FRAME.0 * 0.62 / size.0.max(1.)).min(FRAME.1 * 0.62 / size.1.max(1.));
        Self((low + high) * 0.5, zoom.min(4.5))
    }
    /// A stage with the ones before and after it.
    fn around(n: usize) -> Self {
        let near = &STOPS[n.saturating_sub(1)..(n + 2).min(STOPS.len())];
        Self::of(&near.iter().map(|s| s.0).collect::<Vec<_>>())
    }
    fn css(self) -> String {
        let at = FRAME * 0.5 - self.0 * self.1;
        format!(
            "translate({:.1}px,{:.1}px) scale({:.3})",
            at.0, at.1, self.1
        )
    }
}
/// The map on the way from one stage to another. Without a move it zooms in on the stage.
pub fn draw(from: usize, to: usize) -> String {
    let (a, b) = (STOPS[from].0, STOPS[to].0);
    let end = View::around(to);
    let (start, middle) = if from == to {
        let all = View::of(&STOPS.map(|s| s.0));
        (all, all)
    } else {
        (View::around(from), View::of(&[a, b]))
    };
    // Dots, lines and names keep their size on screen, however close the camera ends up.
    let u = 1. / end.1;
    let mut out = format!(
        "<svg viewBox='0 0 {} {}' role=img aria-label='Map of Denver: stage {} of {}, {}'>\
         <g class=cam style='--a:{};--m:{};--b:{}'>\
         <g fill=none stroke-linejoin=round stroke-linecap=round>\
         <path d='{ROADS}' stroke=#5d6b76 stroke-width={:.2} />\
         <path d='{COLFAX}' stroke=#a8812f stroke-width={:.2} />\
         <path d='{CREEK}' stroke=#3f8fb8 stroke-width={:.2} />\
         <path d='{PLATTE}' stroke=#3f8fb8 stroke-width={:.2} />",
        FRAME.0,
        FRAME.1,
        to + 1,
        STOPS.len(),
        CAMPAIGN[to].name(),
        start.css(),
        middle.css(),
        end.css(),
        4. * u,
        4. * u,
        3.5 * u,
        8. * u,
    );
    for n in 1..STOPS.len() {
        let (p, q) = (STOPS[n - 1].0, STOPS[n].0);
        let line = format!("M{:.1} {:.1} {:.1} {:.1}", p.0, p.1, q.0, q.1);
        let _ = write!(
            out,
            "<path d='{line}' stroke=#ff6a3c stroke-opacity=.55 stroke-width={:.2} stroke-dasharray='{:.2} {:.2}' />",
            4. * u,
            9. * u,
            11. * u
        );
        if n <= to {
            let fresh = if n == to && from + 1 == to {
                " class=fresh"
            } else {
                ""
            };
            let _ = write!(
                out,
                "<path{fresh} d='{line}' pathLength=1 stroke=#d2ff34 stroke-width={:.2} />",
                7. * u
            );
        }
    }
    out.push_str("</g>");
    for (name, x, y) in AREAS {
        let _ = write!(
            out,
            "<text class=area transform='translate({x} {y}) scale({u:.4})' text-anchor=middle>{name}</text>"
        );
    }
    for (n, &(p, side)) in STOPS.iter().enumerate() {
        let near = n.abs_diff(to) < 2;
        let (fill, ink) = match n {
            _ if n < to => ("#d2ff34", "#101d28"),
            _ if n == to => ("#ff4d59", "#fff"),
            _ => ("#22323e", "#dfe9ee"),
        };
        let r = if near { 21. } else { 9. };
        let _ = write!(
            out,
            "<g transform='translate({:.1} {:.1}) scale({u:.4})'><circle r={r} fill={fill} stroke=#091119 stroke-width=4 />",
            p.0, p.1
        );
        if near {
            let (x, y, anchor) = match side {
                0 => (32, 10, "start"),
                1 => (-32, 10, "end"),
                // The squad's pin stands above its own stage.
                2 if n != to => (0, -34, "middle"),
                _ => (0, 56, "middle"),
            };
            let _ = write!(
                out,
                "<text y=8 text-anchor=middle font-size=22 fill={ink}>{}</text><text class='place{}' x={x} y={y} text-anchor={anchor}>{}</text>",
                n + 1,
                if n == to { " here" } else { "" },
                CAMPAIGN[n].name()
            );
        }
        out.push_str("</g>");
    }
    let spot = |p: V| format!("translate({:.1}px,{:.1}px) scale({u:.4})", p.0, p.1);
    let _ = write!(
        out,
        "<g class=squad style='--a:{};--b:{}'><circle class=ping r=24 /><path d='M0 -24C-34 -62 -24 -96 0 -96S34 -62 0 -24Z' fill=#fff stroke=#091119 stroke-width=4 /><path d='M0 -84l5 11 12 1-9 8 3 12-11-6-11 6 3-12-9-8 12-1z' fill=#ff4d59 /></g>\
         </g></svg><h3>Denver<b>{to} of {} taken back</b></h3><small>Map data © OpenStreetMap contributors</small>",
        spot(a),
        spot(b),
        STOPS.len()
    );
    out
}
#[test]
fn every_leg_of_the_route_keeps_both_ends_in_view() {
    let inside = |v: View, p: V| {
        let q = FRAME * 0.5 + (p - v.0) * v.1;
        (0. ..=FRAME.0).contains(&q.0) && (100. ..=FRAME.1).contains(&q.1)
    };
    for to in 0..STOPS.len() {
        for from in 0..STOPS.len() {
            let (a, b) = (STOPS[from].0, STOPS[to].0);
            assert!(inside(View::around(to), b), "{to}");
            if from != to {
                let v = View::of(&[a, b]);
                assert!(inside(v, a) && inside(v, b), "{from} to {to}");
            }
            let svg = draw(from, to);
            assert!(!svg.contains("NaN") && !svg.contains("inf"));
            assert!(svg.contains(CAMPAIGN[to].name()));
            assert_eq!(svg.contains("class=fresh"), from + 1 == to);
        }
    }
}
