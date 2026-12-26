// Campaign bearings in CSS pixels, independent of framebuffer resolution.
use super::*;

const ARROWS: usize = 4;
const SLOTS: usize = 5; // Largest collection, including the Capitol.

// The server moves spawns to clear ground. Even a Hold circle belongs to a
// live target there. Never fall back to the drawing grid after it disappears.
fn open(s: &State, p: &Player) -> bool {
    !s.hill
        && p.dead == 0
        && p.role == Role::Target(s.level)
        && s.coop
            .as_ref()
            .is_some_and(|c| c.phase == Phase::Objective && c.goal < 100)
}

fn radar_point(q: V) -> V {
    q * (1. / (q.0.abs() / 38.).max(q.1.abs() / 28.).max(1.))
}

pub fn stars(s: &State) -> String {
    let mut radar = String::new();
    for p in s.players.iter().filter(|p| open(s, p)) {
        let q = radar_point(screen(p.p * (1. / s.scale()), 0.));
        let _ = write!(
            radar,
            "<use href='#quest-star' transform='translate({} {})'/>",
            q.0, q.1
        );
    }
    radar
}

#[derive(Clone, Copy, Default)]
struct Rect(V, V);
impl Rect {
    fn contains(self, p: V) -> bool {
        let Rect(a, b) = self;
        p.0 >= a.0 && p.0 <= b.0 && p.1 >= a.1 && p.1 <= b.1
    }
    fn grow(self, r: f32) -> Self {
        Self(self.0 - V(r, r), self.1 + V(r, r))
    }
    fn edge(self, from: V, to: V) -> V {
        let d = to - from;
        let k = |x: f32, a: f32, b: f32, v: f32| {
            if v > 0. {
                (b - x) / v
            } else if v < 0. {
                (a - x) / v
            } else {
                f32::INFINITY
            }
        };
        let Rect(a, b) = self;
        from + d * k(from.0, a.0, b.0, d.0)
            .min(k(from.1, a.1, b.1, d.1))
            .min(1.)
    }
}

#[derive(Default)]
pub struct Layout {
    safe: Rect,
    blocks: Vec<Rect>,
}

#[derive(Default)]
pub struct Guide {
    pub layout: Layout,
    marks: Vec<Mark>,
    pool: Vec<Pin>,
    count: usize,
    large: bool,
}

#[derive(Clone, Copy)]
struct Mark {
    id: u32,
    meters: f32,
    aim: V,
    above: V,
    arrow: bool,
    enemy: bool,
    elite: bool,
}

// Campaign foes always play on team one. Pending arrivals still count.
fn stragglers(s: &State, c: &Coop) -> bool {
    c.phase == Phase::Wave
        && c.queued == 0
        && s.players
            .iter()
            .filter(|p| p.team == 1 && p.dead == 0)
            .take(3)
            .count()
            <= 2
}

fn select(
    out: &mut Vec<Mark>,
    s: &State,
    me: &Player,
    view: V,
    span: f32,
    center: V,
    hud: &Layout,
) {
    out.clear();
    let Some(c) = s.coop.as_ref().filter(|_| !s.hill) else {
        return;
    };
    let foe = |p: &&Player| p.dead == 0 && p.team != me.team;
    let last = stragglers(s, c);
    let mut visible = false;
    for p in s.players.iter().filter(foe) {
        let enemy = !open(s, p);
        if enemy
            && !(last
                || matches!(
                    (c.phase, p.role),
                    (Phase::Boss, Role::Boss(_)) | (Phase::Wave, Role::Elite(_))
                ))
        {
            continue;
        }
        let above = center + screen(p.p - view, p.height + p.role.figure().tall) * span;
        let aim = center + screen(p.p - view, p.height + p.role.figure().tall * 0.5) * span;
        let arrow = !hud.free(aim, 0.);
        visible |= !arrow;
        if !enemy || arrow {
            out.push(Mark {
                id: p.id,
                meters: (p.p - me.p).len(),
                aim,
                above,
                arrow,
                enemy,
                elite: matches!(p.role, Role::Elite(_)),
            });
        }
    }
    if last && visible {
        out.retain(|m| m.elite);
    }
    out.sort_unstable_by(|a, b| a.meters.total_cmp(&b.meters).then(a.id.cmp(&b.id)));
    let mut n = 0;
    out.retain(|m| {
        if m.arrow {
            n += 1;
        }
        !m.arrow || n <= ARROWS
    });
}

impl Layout {
    fn free(&self, p: V, r: f32) -> bool {
        self.safe.grow(-r).contains(p) && !self.blocks.iter().any(|b| b.grow(r).contains(p))
    }

    // The nearest free point lies on a side of an inflated obstacle, or at
    // the intersection of two sides. Include pins already placed this frame.
    fn place(&self, want: V, r: f32) -> Option<V> {
        if self.free(want, r) {
            return Some(want);
        }
        let mut best = None;
        let mut cost = f32::INFINITY;
        let bounds = self.safe.grow(-r);
        let sides = self
            .blocks
            .iter()
            .map(|b| b.grow(r + 1.))
            .chain([bounds, Rect(want, want)]);
        for Rect(a, b) in sides.clone() {
            for x in [a.0, b.0] {
                if (x - want.0).powi(2) >= cost {
                    continue;
                }
                for Rect(c, d) in sides.clone() {
                    for y in [c.1, d.1] {
                        let p = V(x, y);
                        let delta = p - want;
                        let dist = delta.dot(delta);
                        if dist < cost && self.free(p, r) {
                            best = Some(p);
                            cost = dist;
                        }
                    }
                }
            }
        }
        best
    }

    // Batch all layout reads before this frame writes any styles. Includes
    // floating sticks, wrapped captions, HUD zoom and the phone's safe insets.
    pub fn measure(&mut self, s: &State) {
        let Some(c) = &s.coop else { return };
        let needed = match c.phase {
            Phase::Wave => {
                stragglers(s, c)
                    || s.players
                        .iter()
                        .any(|p| matches!(p.role, Role::Elite(_)) && p.dead == 0)
            }
            Phase::Objective | Phase::Boss => true,
            _ => false,
        };
        if !needed {
            return;
        }
        self.blocks.clear();
        let doc = page();
        for selector in [
            "#bearings",
            ".radar",
            ".score",
            ".boss",
            ".life",
            ".ammo",
            "#rack",
            "#special",
            "#special span",
            ".message",
            "#speech p",
            "#menu",
            "#closer",
            "#wider",
            "#jet",
            "#walk",
            "#aim",
            ".feed",
            ".proof",
        ] {
            let Some(node) = doc.query_selector(selector).ok().flatten() else {
                continue;
            };
            let b = node.get_bounding_client_rect();
            let rect = Rect(
                V(b.left() as f32, b.top() as f32),
                V(b.right() as f32, b.bottom() as f32),
            );
            if selector == "#bearings" {
                self.safe = rect;
            } else if b.width() > 0. && b.height() > 0. {
                self.blocks.push(rect);
            }
        }
    }
}

impl Client {
    pub fn bearings(&mut self, s: &State, me: Option<&Player>, view: V, span: f32, t: f32) {
        let large = s.coop.is_some()
            && !s.hill
            && me.is_some()
            && (self.keys.contains("KeyG") || self.touch.map.is_some());
        let guide = &mut self.guide;
        if large != guide.large {
            el("map").set_class_name(if large { "expanded" } else { "" });
            guide.large = large;
        }
        let center = self.wh * 0.5;
        let marks = &mut guide.marks;
        if let Some(me) = me.filter(|_| !large) {
            select(marks, s, me, view, span, center, &guide.layout);
        } else {
            marks.clear();
        }
        let count = if s.coop.is_some() {
            s.players.iter().filter(|p| open(s, p)).count()
        } else {
            0
        };
        if count != guide.count {
            self.radar_at = 0.;
            guide.count = count;
        }
        if !marks.is_empty() && guide.pool.is_empty() {
            guide.pool = (0..SLOTS).map(|_| Pin::new()).collect();
        }
        for pin in &mut guide.pool {
            if pin.id.is_some_and(|id| !marks.iter().any(|m| m.id == id)) {
                pin.id = None;
                pin.opacity(0.);
            }
        }
        for (i, m) in marks.iter().enumerate() {
            let mut scale = (self.wh.0.min(self.wh.1) / 480.).clamp(0.78, 1.4)
                * if i == 0 { 1.12 } else { 0.95 };
            let mut r = (if m.arrow { 34. } else { 15. }) * scale + 2.;
            let want = if m.arrow {
                guide.layout.safe.grow(-r).edge(center, m.aim)
            } else {
                m.above - V(0., 38. + r + (t * 3.).sin() * 3.)
            };
            // A wrapped caption can briefly leave only a narrow strip.
            let Some(at) = guide.layout.place(want, r).or_else(|| {
                scale *= 0.8;
                r *= 0.8;
                guide.layout.place(want, r)
            }) else {
                if let Some(pin) = guide.pool.iter_mut().find(|p| p.id == Some(m.id)) {
                    pin.opacity(0.);
                }
                continue;
            };
            let Some(ix) = guide
                .pool
                .iter()
                .position(|p| p.id == Some(m.id))
                .or_else(|| guide.pool.iter().position(|p| p.id.is_none()))
            else {
                continue;
            };
            let pin = &mut guide.pool[ix];
            let fresh = pin.id != Some(m.id);
            if fresh {
                pin.id = Some(m.id);
                pin.since = t;
            }
            let eased = pin.at + (at - pin.at) * (1. - (-24. * (t - pin.last).max(0.)).exp());
            let at = if !fresh && m.arrow && pin.arrow && guide.layout.free(eased, r) {
                eased
            } else {
                at
            };
            pin.show(*m, at, scale, t, i == 0);
            guide.layout.blocks.push(Rect(at, at).grow(r));
        }
    }
}

struct Pin {
    node: HtmlElement,
    face: HtmlElement,
    tip: HtmlElement,
    digits: [HtmlElement; 3],
    label: HtmlElement,
    id: Option<u32>,
    since: f32,
    last: f32,
    at: V,
    arrow: bool,
    meters: Option<u32>,
}

fn style(node: &HtmlElement, key: &str, val: &str) {
    let _ = node.style().set_property(key, val);
}

impl Pin {
    fn new() -> Self {
        let node: HtmlElement = page().create_element("div").unwrap().unchecked_into();
        node.set_class_name("bearing");
        // Slide preprinted digits only when the rounded distance changes.
        let digit = "<i>0\n1\n2\n3\n4\n5\n6\n7\n8\n9</i>";
        node.set_inner_html(&format!("<svg viewBox='-5 -5 10 10'><use href='#quest-star'/></svg><div><b>{digit}{digit}{digit}m</b><span></span></div>"));
        el("bearings").append_child(&node).unwrap();
        let child = |s: &str| node.query_selector(s).unwrap().unwrap().unchecked_into();
        Self {
            face: child("div"),
            tip: child("span"),
            label: child("b"),
            digits: [
                child("i:first-child"),
                child("i:nth-child(2)"),
                child("i:last-child"),
            ],
            node,
            id: None,
            since: 0.,
            last: 0.,
            at: V::default(),
            arrow: false,
            meters: None,
        }
    }
    fn opacity(&self, a: f32) {
        style(&self.node, "opacity", &format!("{a:.2}"));
    }
    fn show(&mut self, m: Mark, at: V, scale: f32, t: f32, first: bool) {
        self.last = t;
        self.at = at;
        if self.arrow != m.arrow || self.since == t {
            self.arrow = m.arrow;
            self.node.set_class_name(if m.enemy {
                "bearing hostile"
            } else if m.arrow {
                "bearing gold-pin"
            } else {
                "bearing"
            });
            style(&self.face, "opacity", if m.arrow { "1" } else { "0" });
        }
        style(
            &self.node,
            "transform",
            &format!(
                "translate3d({:.1}px,{:.1}px,0) scale({scale:.2})",
                at.0, at.1
            ),
        );
        self.opacity(((t - self.since) * 5.).min(1.) * if first { 1. } else { 0.84 });
        if m.arrow {
            let d = m.aim - at;
            style(
                &self.tip,
                "transform",
                &format!("rotate({:.4}rad)", d.0.atan2(-d.1)),
            );
            let meters = m.meters.round() as u32;
            if self.meters != Some(meters) {
                self.meters = Some(meters);
                let offset = match meters {
                    0..=9 => "-1ch",
                    10..=99 => "-0.5ch",
                    _ => "0",
                };
                style(&self.label, "transform", &format!("translateX({offset})"));
                for (digit, div) in self.digits.iter().zip([100, 10, 1]) {
                    let row = if div > 1 && meters < div {
                        10
                    } else {
                        meters / div % 10
                    };
                    style(digit, "transform", &format!("translateY(-{}px)", row * 14));
                }
            }
        }
    }
}

pub fn on_radar(at: V) -> bool {
    page()
        .query_selector(".radar")
        .ok()
        .flatten()
        .is_some_and(|e| {
            let b = e.get_bounding_client_rect();
            Rect(
                V(b.left() as f32, b.top() as f32),
                V(b.right() as f32, b.bottom() as f32),
            )
            .contains(at)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn campaign(level: Level, phase: Phase) -> State {
        State {
            level,
            coop: Some(Coop {
                phase,
                ..Default::default()
            }),
            ..Default::default()
        }
    }
    fn actor(id: u32, role: Role, x: f32) -> Player {
        Player {
            id,
            role,
            team: 1,
            bot: true,
            p: V(x, 0.),
            ..Default::default()
        }
    }
    fn pins(s: &State) -> Vec<Mark> {
        let mut out = vec![];
        let hud = Layout {
            safe: Rect(V(0., 0.), V(400., 300.)),
            ..Default::default()
        };
        select(
            &mut out,
            s,
            &Player::default(),
            V::default(),
            20.,
            V(200., 150.),
            &hud,
        );
        out
    }

    #[test]
    fn every_side_and_corner() {
        let center = V(400., 200.);
        let safe = Rect(V(40., 20.), V(760., 380.));
        for x in [-360., 0., 360.] {
            for y in [-180., 0., 180.] {
                let d = V(x, y);
                if d != V::default() {
                    assert_eq!(safe.edge(center, center + d * 3.), center + d);
                }
            }
        }
        assert_eq!(radar_point(V(76., -56.)), V(38., -28.));
    }

    #[test]
    fn four_behind_the_radar_clear_the_notch_and_each_other() {
        for wh in [V(844., 390.), V(390., 844.)] {
            let mut hud = Layout {
                safe: Rect(V(44., 44.), wh - V(30., 22.)),
                blocks: vec![
                    Rect(V(44., 44.), V(162., 135.)),
                    Rect(V(20., wh.1 - 120.), wh),
                ],
            };
            let hidden = V(90., 85.);
            assert!(!hud.free(hidden, 0.));
            for _ in 0..4 {
                let at = hud.place(hidden, 30.).unwrap();
                assert!(hud.free(at, 30.));
                hud.blocks.push(Rect(at, at).grow(30.));
            }
        }
    }

    #[test]
    fn every_stage_uses_live_targets_even_while_safe_or_partly_held() {
        for level in CAMPAIGN.into_iter().chain([Level::Capitol]) {
            let mut s = campaign(level, Phase::Objective);
            let here = stage(level);
            assert!(here.targets.len() <= SLOTS);
            for (i, &at) in here.targets.iter().enumerate() {
                let mut p = actor(i as u32, Role::Target(level), 0.);
                p.p = at * SCALE;
                if here.goal != Goal::Smash {
                    p.safe = HZ;
                }
                s.players.push(p);
            }
            s.players.push(actor(99, Role::Comrade, 40.));
            if matches!(here.goal, Goal::Hold(_)) {
                s.coop.as_mut().unwrap().goal = 99;
                assert_eq!(pins(&s).len(), 1);
                s.coop.as_mut().unwrap().goal = 100;
                assert!(pins(&s).is_empty() && stars(&s).is_empty());
                s.coop.as_mut().unwrap().goal = 0;
            }
            assert_eq!(stars(&s).matches("#quest-star").count(), here.targets.len());
            s.players[0].dead = 1;
            assert_eq!(
                stars(&s).matches("#quest-star").count(),
                here.targets.len() - 1
            );
            assert!(pins(&s).iter().all(|m| m.id != 0 && !m.enemy));
        }
    }

    #[test]
    fn only_offscreen_targets_count_toward_four() {
        let level = Level::Zoo;
        let mut s = campaign(level, Phase::Objective);
        s.players = (1..=5)
            .rev()
            .map(|i| actor(i, Role::Target(level), 20. + i as f32))
            .collect();
        let selected = pins(&s);
        assert_eq!(
            selected.iter().map(|m| m.id).collect::<Vec<_>>(),
            [1, 2, 3, 4]
        );
        assert_eq!(selected[0].meters, 21.);
        s.players[0].p = V::default();
        let selected = pins(&s);
        assert_eq!(selected.len(), 5);
        assert!(!selected[0].arrow);
    }

    #[test]
    fn stragglers_elites_bosses_and_non_campaign_modes() {
        let l = Level::Mall;
        let mut s = campaign(l, Phase::Wave);
        s.players = vec![
            actor(1, Role::Comrade, 25.),
            actor(2, Role::Minion(l), -25.),
        ];
        assert_eq!(pins(&s).len(), 2);
        s.players[1].p = V::default();
        assert!(pins(&s).is_empty());
        s.players[1].p = V(-25., 0.);
        s.coop.as_mut().unwrap().queued = 1;
        assert!(pins(&s).is_empty());
        s.players.push(actor(3, Role::Elite(l), 30.));
        assert_eq!(pins(&s)[0].id, 3);
        s.coop.as_mut().unwrap().phase = Phase::Boss;
        s.players.push(actor(4, Role::Boss(l), -30.));
        assert_eq!(pins(&s)[0].id, 4);
        assert!(stars(&s).is_empty());
        s.players.push(actor(5, Role::Target(l), 20.));
        s.hill = true;
        assert!(pins(&s).is_empty());
        s.coop = None;
        s.hill = false;
        assert!(pins(&s).is_empty() && stars(&s).is_empty());
    }
}
