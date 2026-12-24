// The way through Denver, shown before every stage of the campaign.
// It can be dragged and zoomed, and the host picks the next stage on it.
// Traced from docs/campaign-map.png. Map data © OpenStreetMap contributors.
use crate::{el, html, win};
use rumble_sim::*;
use std::fmt::Write;

/// Stages in campaign order, and the side of the dot their name goes on if it
/// fits there: right, left, above or below.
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

/// How far in and out the map goes.
const ZOOM: (f32, f32) = (0.3, 12.);
/// The middle of the picture stays inside this part of the map.
const LAND: (V, V) = (V(0., 40.), V(1560., 790.));

/// Where the camera looks and how close it is.
#[derive(Clone, Copy, Debug, PartialEq)]
struct View(V, f32);
impl Default for View {
    fn default() -> Self {
        Self::of(&STOPS.map(|s| s.0))
    }
}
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
    /// Where a place on the map is in the picture, and the other way round.
    fn project(self, p: V) -> V {
        FRAME * 0.5 + (p - self.0) * self.1
    }
    fn place(self, at: V) -> V {
        self.0 + (at - FRAME * 0.5) * (1. / self.1)
    }
    fn held(self) -> Self {
        let (low, high) = LAND;
        Self(
            V(self.0.0.clamp(low.0, high.0), self.0.1.clamp(low.1, high.1)),
            self.1,
        )
    }
    /// Closer by `k`, while the place at `at` stays under the pointer.
    fn zoomed(self, at: V, k: f32) -> Self {
        let zoom = (self.1 * k).clamp(ZOOM.0, ZOOM.1);
        Self(self.place(at) - (at - FRAME * 0.5) * (1. / zoom), zoom).held()
    }
    fn dragged(self, by: V) -> Self {
        Self(self.0 - by * (1. / self.1), self.1).held()
    }
    fn toward(self, b: Self, k: f32) -> Self {
        let k = k.clamp(0., 1.);
        let k = k * k * (3. - 2. * k);
        let zoom = self.1 + (b.1 - self.1) * k;
        let origin = |v: Self| v.0 * v.1;
        let at = origin(self) + (origin(b) - origin(self)) * k;
        Self(at * (1. / zoom), zoom)
    }
    fn css(self) -> String {
        let at = FRAME * 0.5 - self.0 * self.1;
        // Dots, lines and names divide by the zoom, so they keep their size.
        format!(
            "--u:{:.5};transform:translate({:.2}px,{:.2}px) scale({:.4})",
            1. / self.1,
            at.0,
            at.1,
            self.1
        )
    }
}
/// A camera move: the long way past both stages, or a quick glide.
#[derive(Clone, Copy)]
enum Flight {
    March([View; 3], f32),
    Glide(View, View, f32),
}
impl Flight {
    fn at(self, t: f32) -> View {
        match self {
            Self::March([a, m, b], start) => {
                let k = (t - start - 0.5) / 4.;
                if k < 0.35 {
                    a.toward(m, k / 0.35)
                } else {
                    m.toward(b, (k - 0.6) / 0.4)
                }
            }
            Self::Glide(a, b, start) => a.toward(b, (t - start) / 0.25),
        }
    }
    fn over(self, t: f32) -> bool {
        match self {
            Self::March(_, start) => t - start > 4.5,
            Self::Glide(_, _, start) => t - start > 0.25,
        }
    }
}
/// How much of a stage there is room for: a dot, its number, or its name on one side.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Look {
    Dot,
    Number,
    Name(u8),
}
type Box4 = (V, V);
fn clash(a: Box4, b: Box4) -> bool {
    a.0.0 < b.1.0 && b.0.0 < a.1.0 && a.0.1 < b.1.1 && b.0.1 < a.1.1
}
/// Room for a stage's name beside its dot.
fn plate(at: V, n: usize, side: u8, here: bool) -> Box4 {
    let size = if here { 44. } else { 32. };
    let wide = CAMPAIGN[n].name().chars().count() as f32 * size * 0.5;
    let (x, y) = match side {
        0 => (at.0 + 30., at.1 + 10.),
        1 => (at.0 - 30. - wide, at.1 + 10.),
        2 => (at.0 - wide * 0.5, at.1 - 34.),
        _ => (at.0 - wide * 0.5, at.1 + 56.),
    };
    (V(x, y - size * 0.85), V(x + wide, y + size * 0.15))
}
/// What to show of every stage at this zoom without covering another one.
/// The stage the squad is at comes first, then its neighbours.
fn looks(zoom: f32, to: usize) -> [Look; STOPS.len()] {
    let at = STOPS.map(|s| s.0 * zoom);
    let round = |n: usize, r: f32| (at[n] - V(r, r), at[n] + V(r, r));
    let mut order: Vec<usize> = (0..STOPS.len()).collect();
    order.sort_by_key(|n| n.abs_diff(to));
    let mut out = [Look::Dot; STOPS.len()];
    // The squad's pin stands on its stage.
    let mut taken = vec![(at[to] - V(29., 98.), at[to] + V(29., 0.))];
    let mut dots: Vec<Box4> = Vec::new();
    for &n in &order {
        let big = round(n, 24.);
        if n == to || !dots.iter().chain(&taken).any(|b| clash(*b, big)) {
            out[n] = Look::Number;
            dots.push(big);
        }
    }
    dots.extend(
        (0..out.len())
            .filter(|&n| out[n] == Look::Dot)
            .map(|n| round(n, 11.)),
    );
    taken.extend(dots);
    for &n in &order {
        if out[n] == Look::Dot {
            continue;
        }
        let first = STOPS[n].1;
        let fits = [first, 0, 1, 3, 2].into_iter().find(|&side| {
            let name = plate(at[n], n, side, n == to);
            !taken.iter().any(|b| clash(*b, name))
        });
        if let Some(side) = fits.or((n == to).then_some(first)) {
            out[n] = Look::Name(side);
            taken.push(plate(at[n], n, side, n == to));
        }
    }
    out
}
/// What letting go of the map asks for.
#[derive(Debug, PartialEq)]
enum Tap {
    Nothing,
    /// Zoom in this much to tell them apart.
    Closer(f32),
    Stage(usize),
}
/// The stage under a tap. `near` is the reach in the picture. A finger that
/// covers two of them zooms in first.
fn tapped(view: View, at: V, near: f32, finger: bool) -> Tap {
    let mut close: Vec<_> = STOPS
        .iter()
        .enumerate()
        .map(|(n, s)| ((view.project(s.0) - at).len(), n))
        .filter(|s| s.0 < near)
        .collect();
    close.sort_by(|a, b| a.0.total_cmp(&b.0));
    match close[..] {
        [] => Tap::Nothing,
        [_, _, ..] if finger && view.1 < ZOOM.1 * 0.99 => {
            let next = |a: &(f32, usize)| {
                let apart = STOPS.iter().enumerate().filter(|s| s.0 != a.1);
                apart
                    .map(|s| (s.1.0 - STOPS[a.1].0).len())
                    .fold(f32::MAX, f32::min)
            };
            Tap::Closer((near * 1.3 / (next(&close[0]) * view.1)).max(1.5))
        }
        [(_, n), ..] => Tap::Stage(n),
    }
}
/// The stage whose name is under `at`.
fn named(view: View, looks: &[Look], to: usize, at: V) -> Option<usize> {
    looks.iter().enumerate().find_map(|(n, look)| {
        let Look::Name(side) = *look else { return None };
        let (low, high) = plate(view.project(STOPS[n].0), n, side, n == to);
        let inside = (low.0..=high.0).contains(&at.0) && (low.1..=high.1).contains(&at.1);
        inside.then_some(n)
    })
}
/// The open map: its camera and the fingers on it.
#[derive(Default)]
pub struct Atlas {
    view: View,
    flight: Option<Flight>,
    to: usize,
    /// The player has moved the camera, so it no longer follows the squad.
    moved: bool,
    /// The stage this player asked for.
    asked: Option<usize>,
    fingers: Vec<(i32, V)>,
    /// How far the pointer went since it came down, and whether there were ever two.
    strayed: f32,
    over: Option<usize>,
    shown: Option<View>,
    looks: Vec<Look>,
    hint: String,
}
impl Atlas {
    /// Shows the way from one stage to another. `again`: the map was open already.
    pub fn open(&mut self, from: usize, to: usize, again: bool, t: f32) {
        let seen = |v: View| {
            let p = v.project(STOPS[to].0);
            (60. ..FRAME.0 - 60.).contains(&p.0) && (110. ..FRAME.1 - 60.).contains(&p.1)
        };
        if !again {
            self.moved = false;
            self.fingers.clear();
        }
        let stay = again && self.moved && (self.asked == Some(to) || seen(self.view));
        if !stay {
            let (a, b) = (STOPS[from].0, STOPS[to].0);
            let end = View::around(to);
            let (start, middle) = if from == to {
                (View::default(), View::default())
            } else {
                (View::around(from), View::of(&[a, b]))
            };
            let start = if again { self.view } else { start };
            let still = win()
                .match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
                .is_some_and(|m| m.matches());
            self.moved = false;
            self.view = if still { end } else { start };
            self.flight = (!still).then_some(Flight::March([start, middle, end], t));
        }
        self.to = to;
        self.asked = None;
        self.over = None;
        self.shown = None;
        self.looks.clear();
        self.hint.clear();
        html("route", &draw(from, to));
    }
    pub fn close(&mut self) {
        self.fingers.clear();
    }
    /// Moves the camera and shows what there is room for.
    pub fn step(&mut self, t: f32, hint: String) {
        if let Some(f) = self.flight {
            self.view = f.at(t);
            if f.over(t) {
                self.flight = None;
            }
        }
        if self.shown != Some(self.view) {
            let _ = el("cam").set_attribute("style", &self.view.css());
            let looks = looks(self.view.1, self.to);
            for (n, look) in looks.iter().enumerate() {
                if self.looks.get(n) != Some(look) {
                    let class = match look {
                        Look::Dot => "at stop".into(),
                        Look::Number => "at stop num".into(),
                        Look::Name(side) => format!("at stop num name s{side}"),
                    };
                    let _ = el(&format!("stop{n}")).set_attribute("class", &class);
                }
            }
            self.looks = looks.to_vec();
            self.shown = Some(self.view);
        }
        if self.hint != hint {
            html("hint", &hint);
            self.hint = hint;
        }
    }
    /// A point on the screen in the picture, and how many pixels one unit of it is.
    fn picture(at: V) -> (V, f32) {
        let r = el("chart").get_bounding_client_rect();
        let size = V(r.width() as f32, r.height() as f32);
        let k = (size.0 / FRAME.0).min(size.1 / FRAME.1).max(0.01);
        let corner = V(r.left() as f32, r.top() as f32) + (size - FRAME * k) * 0.5;
        ((at - corner) * (1. / k), k)
    }
    fn grab(&mut self) {
        self.flight = None;
        self.moved = true;
    }
    pub fn press(&mut self, finger: i32, at: V) {
        self.fingers.retain(|f| f.0 != finger);
        if self.fingers.is_empty() {
            self.strayed = 0.;
        } else {
            // Two fingers pinch. Letting go of them picks nothing.
            self.strayed = f32::MAX;
        }
        self.fingers.push((finger, at));
        self.hover(None);
    }
    /// A finger or the mouse moved. Returns false if it is not holding the map.
    pub fn drag(&mut self, finger: i32, to: V) -> bool {
        let Some(i) = self.fingers.iter().position(|f| f.0 == finger) else {
            return false;
        };
        let from = self.fingers[i].1;
        self.strayed += (to - from).len();
        // A tap is never perfectly still.
        if self.strayed < 8. {
            return true;
        }
        self.fingers[i].1 = to;
        self.grab();
        let other = self.fingers.iter().find(|f| f.0 != finger).map(|f| f.1);
        let ((a, _), (b, _)) = (Self::picture(from), Self::picture(to));
        self.view = match other.map(|o| Self::picture(o).0) {
            Some(o) => {
                let k = (b - o).len() / (a - o).len().max(1.);
                self.view.zoomed((a + o) * 0.5, k).dragged((b - a) * 0.5)
            }
            None => self.view.dragged(b - a),
        };
        true
    }
    /// The stage to go to, if this was a tap on one.
    pub fn lift(&mut self, finger: i32, touch: bool, host: bool, t: f32) -> Option<usize> {
        let i = self.fingers.iter().position(|f| f.0 == finger)?;
        let at = self.fingers.remove(i).1;
        if self.strayed >= 8. {
            return None;
        }
        let (at, k) = Self::picture(at);
        let tap = match tapped(self.view, at, if touch { 26. } else { 22. } / k, touch) {
            Tap::Nothing => {
                named(self.view, &self.looks, self.to, at).map_or(Tap::Nothing, Tap::Stage)
            }
            tap => tap,
        };
        match tap {
            Tap::Closer(k) => {
                self.grab();
                self.glide(self.view.zoomed(at, k), t);
                None
            }
            Tap::Stage(n) if host && n != self.to => {
                self.grab();
                self.asked = Some(n);
                Some(n)
            }
            _ => None,
        }
    }
    pub fn cancel(&mut self, finger: i32) {
        self.fingers.retain(|f| f.0 != finger);
    }
    fn glide(&mut self, to: View, t: f32) {
        self.flight = Some(Flight::Glide(self.view, to, t));
    }
    /// The wheel, around the pointer.
    pub fn wheel(&mut self, at: V, by: f32) {
        self.grab();
        self.view = self.view.zoomed(Self::picture(at).0, (-by * 0.002).exp());
    }
    /// The buttons and keys: closer, further, or all of Denver for 0.
    pub fn button(&mut self, k: f32, t: f32) {
        // Quick presses add up.
        let from = match self.flight {
            Some(Flight::Glide(_, end, _)) => end,
            _ => self.view,
        };
        self.grab();
        let to = if k == 0. {
            View::default()
        } else {
            from.zoomed(FRAME * 0.5, k)
        };
        self.glide(to, t);
    }
    /// The mouse rests here: names the stage under it, however crowded the map is.
    pub fn hover(&mut self, at: Option<V>) {
        let over = at.and_then(|at| {
            let (at, k) = Self::picture(at);
            match tapped(self.view, at, 22. / k, false) {
                Tap::Stage(n) => Some(n),
                _ => named(self.view, &self.looks, self.to, at),
            }
        });
        if self.over == over {
            return;
        }
        // The tip stands in for the stage's own dot and name.
        if let Some(n) = self.over.filter(|&n| n != self.to) {
            let _ = el(&format!("stop{n}")).remove_attribute("opacity");
        }
        if let Some(n) = over.filter(|&n| n != self.to) {
            let _ = el(&format!("stop{n}")).set_attribute("opacity", "0");
        }
        self.over = over;
        let _ = el("route")
            .class_list()
            .toggle_with_force("hot", over.is_some());
        let tip = over.filter(|&n| n != self.to).map(|n| {
            format!(
                "<g class=at style='{}'><circle r=24 fill=#fff stroke=#091119 stroke-width=4 /><text y=8 text-anchor=middle font-size=22 fill=#101d28>{}</text><text class='place over' y=-38 text-anchor=middle>{}</text></g>",
                spot(STOPS[n].0),
                n + 1,
                CAMPAIGN[n].name()
            )
        });
        html("tip", &tip.unwrap_or_default());
    }
}
fn spot(p: V) -> String {
    format!("--x:{:.1}px;--y:{:.1}px", p.0, p.1)
}
/// The map with the squad on its way from one stage to another.
fn draw(from: usize, to: usize) -> String {
    let (a, b) = (STOPS[from].0, STOPS[to].0);
    let mut out = format!(
        "<svg id=chart viewBox='0 0 {} {}' role=img aria-label='Map of Denver: stage {} of {}, {}'>\
         <g id=cam>\
         <g fill=none stroke-linejoin=round stroke-linecap=round>\
         <path d='{ROADS}' stroke=#5d6b76 style='--w:4px' />\
         <path d='{COLFAX}' stroke=#a8812f style='--w:4px' />\
         <path d='{CREEK}' stroke=#3f8fb8 style='--w:3.5px' />\
         <path d='{PLATTE}' stroke=#3f8fb8 style='--w:8px' />",
        FRAME.0,
        FRAME.1,
        to + 1,
        STOPS.len(),
        CAMPAIGN[to].name(),
    );
    for n in 1..STOPS.len() {
        let (p, q) = (STOPS[n - 1].0, STOPS[n].0);
        let line = format!("M{:.1} {:.1} {:.1} {:.1}", p.0, p.1, q.0, q.1);
        let _ = write!(
            out,
            "<path class=ahead d='{line}' stroke=#ff6a3c stroke-opacity=.55 style='--w:4px' />"
        );
        if n <= to {
            let fresh = if n == to && from + 1 == to {
                " class=fresh"
            } else {
                ""
            };
            let _ = write!(
                out,
                "<path{fresh} d='{line}' pathLength=1 stroke=#d2ff34 style='--w:7px' />"
            );
        }
    }
    out.push_str("</g>");
    for (name, x, y) in AREAS {
        let _ = write!(
            out,
            "<text class='at area' style='{}' text-anchor=middle>{name}</text>",
            spot(V(x, y))
        );
    }
    for (n, &(p, _)) in STOPS.iter().enumerate() {
        let (fill, ink) = match n {
            _ if n < to => ("#d2ff34", "#101d28"),
            _ if n == to => ("#ff4d59", "#fff"),
            _ => ("#22323e", "#dfe9ee"),
        };
        let _ = write!(
            out,
            "<g id=stop{n} class='at stop' style='{}' fill={fill}><circle class=dot r=9 /><circle class=disc r=21 /><text class=n y=8 fill={ink}>{}</text><text class='place{}'>{}</text></g>",
            spot(p),
            n + 1,
            if n == to { " here" } else { "" },
            CAMPAIGN[n].name()
        );
    }
    let _ = write!(
        out,
        "<g class=squad style='--ax:{:.1}px;--ay:{:.1}px;{}'><circle class=ping r=24 /><path d='M0 -24C-34 -62 -24 -96 0 -96S34 -62 0 -24Z' fill=#fff stroke=#091119 stroke-width=4 /><path d='M0 -84l5 11 12 1-9 8 3 12-11-6-11 6 3-12-9-8 12-1z' fill=#ff4d59 /></g><g id=tip></g>\
         </g></svg><h3>Denver<b>{to} of {} taken back</b><span id=hint></span></h3>\
         <div class=lens><button type=button data-zoom=1.6 aria-label='Zoom in'>+</button><button type=button data-zoom=0.625 aria-label='Zoom out'>−</button><button type=button data-zoom=0 class=all>All</button></div>\
         <small>Map data © OpenStreetMap contributors</small>",
        a.0,
        a.1,
        spot(b),
        STOPS.len()
    );
    out
}
#[test]
fn every_leg_of_the_route_keeps_both_ends_in_view() {
    let inside = |v: View, p: V| {
        let q = v.project(p);
        (0. ..=FRAME.0).contains(&q.0) && (100. ..=FRAME.1).contains(&q.1)
    };
    for to in 0..STOPS.len() {
        for from in 0..STOPS.len() {
            let (a, b) = (STOPS[from].0, STOPS[to].0);
            assert!(inside(View::around(to), b), "{to}");
            if from != to {
                let v = View::of(&[a, b]);
                assert!(inside(v, a) && inside(v, b), "{from} to {to}");
                let trip = Flight::March([View::around(from), v, View::around(to)], 0.);
                assert!(inside(trip.at(0.), a) && inside(trip.at(9.), b));
            }
            let svg = draw(from, to);
            assert!(!svg.contains("NaN") && !svg.contains("inf"));
            assert!(svg.contains(CAMPAIGN[to].name()));
            assert_eq!(svg.contains("class=fresh"), from + 1 == to);
        }
    }
}
#[test]
fn the_map_zooms_around_the_pointer_and_stays_on_denver() {
    let (v, at) = (View::around(4), V(300., 620.));
    let near = |a: V, b: V| (a - b).len() < 0.5;
    assert!(near(v.place(at), v.zoomed(at, 1.7).place(at)));
    assert!(near(v.project(v.place(at)), at));
    let moved = v.dragged(V(50., -30.));
    assert!(near(moved.project(v.place(at)), at + V(50., -30.)));
    let lost = v.dragged(V(1e6, 1e6));
    assert_eq!(lost.0, LAND.0);
    assert_eq!(v.zoomed(at, 1e6).1, ZOOM.1);
    assert_eq!(v.zoomed(at, 1e-6).1, ZOOM.0);
}
#[test]
fn every_stage_can_be_picked_on_the_map() {
    for (n, s) in STOPS.iter().enumerate() {
        // The mouse picks the nearest one even with all of Denver in view.
        let all = View::default();
        assert_eq!(tapped(all, all.project(s.0), 22., false), Tap::Stage(n));
        // A finger zooms in until it covers only one, also on a small phone.
        let (mut v, mut taps) = (all, 0);
        while let Tap::Closer(k) = tapped(v, v.project(s.0), 65., true) {
            v = v.zoomed(v.project(s.0), k);
            taps += 1;
        }
        assert_eq!(tapped(v, v.project(s.0), 65., true), Tap::Stage(n));
        assert!(taps < 2, "{n} takes {taps}");
    }
    assert_eq!(tapped(View::around(0), V(5., 5.), 22., false), Tap::Nothing);
}
#[test]
fn a_stage_can_be_picked_by_its_name() {
    let (view, to) = (View::around(9), 9);
    let all = looks(view.1, to);
    let mut picked = 0;
    for (n, look) in all.iter().enumerate() {
        if let Look::Name(side) = *look {
            let (low, high) = plate(view.project(STOPS[n].0), n, side, n == to);
            assert_eq!(named(view, &all, to, (low + high) * 0.5), Some(n));
            picked += 1;
        }
    }
    assert!(picked > 5);
    assert_eq!(named(view, &all, to, V(-1e5, 0.)), None);
}
#[test]
fn names_never_cover_each_other() {
    for to in 0..STOPS.len() {
        for step in 0..40 {
            let zoom = ZOOM.0 * (ZOOM.1 / ZOOM.0).powf(step as f32 / 39.);
            let all = looks(zoom, to);
            assert!(matches!(all[to], Look::Name(_)));
            let names: Vec<_> = (0..all.len())
                .filter_map(|n| match all[n] {
                    Look::Name(side) if n != to => Some(plate(STOPS[n].0 * zoom, n, side, false)),
                    _ => None,
                })
                .collect();
            for (i, a) in names.iter().enumerate() {
                assert!(!names[..i].iter().any(|b| clash(*a, *b)), "{to} at {zoom}");
            }
        }
        assert!(looks(ZOOM.1, to).iter().all(|l| matches!(l, Look::Name(_))));
    }
}
