mod ending;
mod guide;
mod music;
mod pace;
mod pick;
mod record;
mod render;
mod route;
mod sound;
mod touch;
mod voice;
use render::*;
use rumble_sim::*;
use std::{cell::RefCell, collections::HashSet, fmt::Write, rc::Rc};
use wasm_bindgen::{JsCast, prelude::*};
use web_sys::*;
/// The elements that `tag` fills.
const TAGS: [&str; 2] = ["crit", "stab"];
/// The picture for a weapon slot.
fn loot(slot: usize) -> usize {
    match slot {
        6 => 4,
        8 => 12,
        _ => slot + 4,
    }
}
fn icon(kind: usize) -> String {
    format!(
        "<svg class='glyph' aria-hidden='true' viewBox='0 0 32 24'><use href='#loot{kind}'/></svg>"
    )
}
/// Slam a few words onto the screen. Bigger streaks hit harder.
fn shout(text: &str, streak: u32) {
    let e = el("shout");
    html("shout", text);
    let _ = e.set_attribute(
        "style",
        // Whole sentences need smaller letters.
        &format!(
            "--size:{}",
            (1. + streak.min(10) as f32 * 0.05) * (18. / text.len() as f32).clamp(0.5, 1.)
        ),
    );
    // Swapping between two identical animations restarts it.
    e.set_class_name(if e.class_name() == "a" { "b" } else { "a" });
}
/// Who got `me`, with what, and the place it leaves them in when nobody respawns.
fn verdict(s: &State, me: &Player) -> String {
    let weapon = match (me.hit_weapon, signature(me.hit_weapon)) {
        (_, Some(m)) => m.name,
        (n @ 2..=6, _) => WEAPONS[n as usize - 2],
        (FLAME, _) => WEAPONS[5],
        (SAW, _) => WEAPONS[6],
        (n, _) if explosive(n) => "Explosion",
        (k, _) => arsenal::cause(k).unwrap_or(""),
    };
    let by = me
        .killer_id
        .and_then(|id| s.players.iter().find(|p| p.id == id));
    let mut parts: Vec<String> = match (me.killer_id, by) {
        (Some(0), _) => vec!["Caught outside the zone".into()],
        (_, Some(p)) => vec![format!("By {}", p.name), weapon.into()],
        _ => vec![weapon.into()],
    };
    if s.hill {
        let place = s.standings().iter().position(|p| p.id == me.id);
        parts.push(format!(
            "Place {} of {}",
            place.map_or(0, |i| i + 1),
            s.players.len()
        ));
    }
    parts.retain(|p| !p.is_empty());
    parts.join(" · ")
}
#[test]
fn the_verdict_names_the_killer_and_the_place() {
    let who = |id, dead, eliminated| Player {
        id,
        dead,
        eliminated,
        name: format!("P{id}"),
        ..Default::default()
    };
    let mut me = who(1, 1, 50);
    (me.killer_id, me.hit_weapon) = (Some(2), 3);
    let mut s = State {
        players: vec![me.clone(), who(2, 0, 0), who(3, 0, 0)],
        ..Default::default()
    };
    assert_eq!(verdict(&s, &me), "By P2 · Shotgun");
    s.hill = true;
    assert_eq!(verdict(&s, &me), "By P2 · Shotgun · Place 3 of 3");
    me.killer_id = Some(0);
    assert_eq!(verdict(&s, &me), "Caught outside the zone · Place 3 of 3");
    (me.killer_id, me.hit_weapon, s.hill) = (None, SAW, false);
    assert_eq!(verdict(&s, &me), "Chainsaw");
    me.killer_id = Some(2);
    for kind in [ROCKET, BRAIN] {
        me.hit_weapon = kind;
        assert_eq!(
            verdict(&s, &me),
            format!("By P2 · {}", signature(kind).unwrap().name)
        );
    }
}
/// Flash the edge of the screen, and an arc on the side that the hit came from.
fn wince(from: Option<V>) {
    let again = |e: &HtmlElement| e.set_class_name(if e.class_name() == "a" { "b" } else { "a" });
    again(&el("shade"));
    if let Some(d) = from {
        let e = el("struck");
        let q = screen(d, 0.);
        let _ = e.style().set_property(
            "transform",
            &format!("rotate({:.0}deg)", q.0.atan2(-q.1).to_degrees()),
        );
        again(&e);
    }
}
/// Keep one socket per tab. Reuse the controls, audio and event handlers on return.
fn redial(socket: Rc<RefCell<WebSocket>>) {
    let wait = Closure::once_into_js(move || {
        let url = socket.borrow().url();
        let Ok(next) = WebSocket::new(&url) else {
            redial(socket);
            return;
        };
        let mut old = socket.borrow_mut();
        next.set_binary_type(BinaryType::Arraybuffer);
        next.set_onopen(old.onopen().as_ref());
        next.set_onclose(old.onclose().as_ref());
        next.set_onmessage(old.onmessage().as_ref());
        *old = next;
    });
    let _ = win().set_timeout_with_callback_and_timeout_and_arguments_0(wait.unchecked_ref(), 3000);
}
fn handler(cb: impl FnMut(Event) + 'static) -> js_sys::Function {
    Closure::<dyn FnMut(Event)>::new(cb)
        .into_js_value()
        .unchecked_into()
}
/// What somebody is saying, for whoever plays without sound.
fn caption(who: &str, words: &str) {
    let e = el("speech");
    html("speech", &format!("<p><b>{who}</b>{words}</p>"));
    e.set_class_name(if e.class_name() == "a" { "b" } else { "a" });
}
/// The death banner, with the joke the announcer is telling.
fn obituary(joke: &str, facts: &str) {
    el("shout").set_class_name("");
    let e = el("died");
    html(
        "died",
        &format!("<b>You died</b><span>{joke}</span><small>{facts}</small>"),
    );
    e.set_class_name(if e.class_name() == "a" { "b" } else { "a" });
}
/// Whether anyone close enough for `me` to see just burned to death.
fn burned_near(was: &State, now: &State, me: &Player) -> bool {
    now.players.iter().any(|p| {
        p.dead > 0
            && p.hit_weapon == FLAME
            && !p.role.is_target()
            && (p.p - me.p).len() < 14.
            && was.players.iter().any(|q| q.id == p.id && q.dead == 0)
    })
}
#[test]
fn only_new_deaths_by_fire_nearby_count() {
    let me = Player::default();
    let one = |dead, hit_weapon, x| State {
        players: vec![Player {
            id: 2,
            dead,
            hit_weapon,
            p: V(x, 0.),
            ..Default::default()
        }],
        ..Default::default()
    };
    let alive = one(0, FLAME, 5.);
    assert!(burned_near(&alive, &one(60, FLAME, 5.), &me));
    assert!(!burned_near(&alive, &one(60, 2, 5.), &me));
    assert!(!burned_near(&alive, &one(60, FLAME, 30.), &me));
    assert!(!burned_near(&one(60, FLAME, 5.), &one(59, FLAME, 5.), &me));
}
/// The arena on the radar, drawn once per map. Taller cover is lighter.
fn chart(s: &State) -> String {
    let k = 1. / s.chart();
    let half = s.half() * k;
    let mut out = format!(
        "<rect x='{}' y='{}' width='{}' height='{}' fill='#1b2c39' stroke='#e8f4fa' stroke-width='.6'/>",
        -half.0,
        -half.1,
        half.0 * 2.,
        half.1 * 2.
    );
    for Cover(q, r, kind) in s.walls() {
        let (q, r) = (q * k, r * k);
        let fill = match roof_height(kind) {
            h if h > ALTITUDE => "#8ba3b2",
            h if h > 2. => "#627b8b",
            _ => "#465c6b",
        };
        let _ = write!(
            out,
            "<rect x='{}' y='{}' width='{}' height='{}' fill='{fill}'/>",
            q.0 - r.0,
            q.1 - r.1,
            r.0 * 2.,
            r.1 * 2.
        );
    }
    out
}
/// A line of the kill feed with each name in the color of its side.
fn tinted(line: &str, s: &State, focus: u32) -> String {
    let paint = |name: &str| match s.players.iter().find(|p| p.name == name) {
        Some(p) => {
            let k = if p.id == focus { SELF } else { tone(p.team) };
            format!("<b style='color:{}'>{name}</b>", rgb(k))
        }
        None => name.to_owned(),
    };
    if let Some((by, rest)) = line.split_once("  ×  ") {
        let whom = rest.split("  ·  ").next().unwrap();
        format!("{} × {}{}", paint(by), paint(whom), &rest[whom.len()..])
    } else if let Some((who, what)) = line.split_once(": ") {
        format!("{}: {what}", paint(who))
    } else {
        line.to_owned()
    }
}
#[test]
fn the_feed_colors_names_by_side() {
    let who = |id, name: &str, team| Player {
        id,
        name: name.into(),
        team,
        ..Default::default()
    };
    let s = State {
        players: vec![who(1, "Me", 0), who(2, "Pal", 0), who(3, "Foe", 1)],
        ..Default::default()
    };
    let line = tinted("Pal  ×  Foe", &s, 1);
    assert_eq!(
        line,
        format!(
            "<b style='color:{}'>Pal</b> × <b style='color:{}'>Foe</b>",
            rgb(TEAM[0]),
            rgb(TEAM[1])
        )
    );
    assert!(tinted("Me  ×  Gone", &s, 1).starts_with(&format!("<b style='color:{}'", rgb(SELF))));
    assert_eq!(
        tinted("Pal  ×  Foe  ·  brain-wormed", &s, 1),
        format!("{line}  ·  brain-wormed")
    );
    assert_eq!(
        tinted("Me: BRAIN PARASITES", &s, 1),
        format!("<b style='color:{}'>Me</b>: BRAIN PARASITES", rgb(SELF))
    );
    assert_eq!(tinted("ZONE × Me", &s, 1), "ZONE × Me");
}
// Test the on-screen silhouette, including elevation. The server still
// checks range, spread and cover for every shot.
fn pointed_enemy<'a>(s: &'a State, me: &Player, cam: V, delta: V) -> Option<&'a Player> {
    let mut best = 1.;
    let mut target = None;
    for p in &s.players {
        if !p.opponent(me.id, me.team, s.hill) {
            continue;
        }
        let crawling = p.down > 0;
        let grown = p.role.figure().tall / SOLDIER.tall;
        let middle = if crawling { 0.3 } else { 0.95 * grown };
        let error = delta - screen(p.p - cam, p.height + middle);
        let (x, y) = if crawling {
            (1.03, 0.53)
        } else {
            (0.68 * p.role.figure().bulk, 0.92 * grown)
        };
        let score = (error.0 / x).powi(2) + (error.1 / y).powi(2);
        if score < best {
            best = score;
            target = Some(p);
        }
    }
    target
}
#[test]
fn cursor_selects_enemy_by_projected_height() {
    let mut s = State::default();
    let me = Player {
        height: 2.31,
        ..Default::default()
    };
    let p = V(5., 4.);
    s.players = vec![
        Player {
            p,
            ..Default::default()
        },
        Player {
            team: 1,
            id: 2,
            p,
            ..Default::default()
        },
        Player {
            team: 1,
            id: 2,
            p,
            height: 2.31,
            ..Default::default()
        },
    ];
    for height in [0., 2.31] {
        let target = pointed_enemy(&s, &me, me.p, screen(p, height + 1.06)).unwrap();
        assert_eq!(target.team, 1);
        assert_eq!(target.height, height);
    }
    assert!(pointed_enemy(&s, &me, me.p, V(15., 15.)).is_none());
}
fn win() -> Window {
    web_sys::window().unwrap()
}
fn el(id: &str) -> HtmlElement {
    win()
        .document()
        .unwrap()
        .get_element_by_id(id)
        .unwrap()
        .unchecked_into()
}
fn root() -> Element {
    win().document().unwrap().document_element().unwrap()
}
/// Call a browser method that may be missing or refuse, and carry on either way.
fn attempt(on: &JsValue, name: &str, with: &JsValue) -> Option<js_sys::Promise> {
    let f = js_sys::Reflect::get(on, &name.into()).ok()?;
    let promise = f.dyn_ref::<js_sys::Function>()?.call1(on, with).ok()?;
    let promise = promise.dyn_into::<js_sys::Promise>().ok()?;
    let ignore = Closure::once_into_js(|| {});
    let _ = js_sys::Reflect::get(&promise, &"catch".into())
        .ok()
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
        .and_then(|f| f.call1(&promise, &ignore).ok());
    Some(promise)
}
/// Phones hide their address bar and turn sideways, where they allow it.
fn fill_screen() {
    attempt(&root(), "requestFullscreen", &JsValue::UNDEFINED);
    if let Ok(o) = js_sys::Reflect::get(&win(), &"screen".into())
        .and_then(|s| js_sys::Reflect::get(&s, &"orientation".into()))
    {
        attempt(&o, "lock", &"landscape".into());
    }
}
fn html(id: &str, v: &str) {
    el(id).set_inner_html(v)
}
#[wasm_bindgen]
extern "C" {
    /// In `index.html`. Tells `done` whether the text really is in the clipboard.
    #[wasm_bindgen(js_name = copyText)]
    fn copy_text(text: &str, done: &js_sys::Function);
}
/// Put the invite in the clipboard, and let the button say how that went.
fn copy(button: &Element, link: String) {
    let b = button.clone();
    let url = if link.contains("://") {
        link
    } else {
        format!("http://{link}")
    };
    let done = Closure::once_into_js(move |ok: JsValue| {
        // Without its class for a moment, a second copy would not animate again.
        b.set_class_name("");
        let _ = b.get_bounding_client_rect();
        let (class, text) = if ok.is_truthy() {
            ("copied", "✓ COPIED")
        } else {
            ("failed", "COULD NOT COPY")
        };
        b.set_class_name(class);
        b.set_text_content(Some(text));
    });
    copy_text(&url, done.unchecked_ref());
}
fn page() -> Document {
    win().document().unwrap()
}
fn bind(t: &EventTarget, k: &str, mut cb: impl FnMut(Event) + 'static) {
    let f = Closure::<dyn FnMut(Event)>::new(move |e| cb(e));
    t.add_event_listener_with_callback(k, f.as_ref().unchecked_ref())
        .unwrap();
    f.forget();
}
/// The element around an event's target that matches.
fn within(e: &Event, what: &str) -> Option<Element> {
    let on = e.target()?.dyn_into::<Element>().ok()?;
    on.closest(what).ok().flatten()
}
/// How far the wheel turned, in pixels.
fn notch(e: &WheelEvent) -> f32 {
    let unit = match e.delta_mode() {
        1 => 16.,
        2 => 600.,
        _ => 1.,
    };
    e.delta_y() as f32 * unit
}
/// Before anyone deploys both kinds of match are on offer. After that, only the
/// one that runs.
fn offer(running: Option<bool>) {
    el("versus").set_hidden(running == Some(true));
    el("king").set_hidden(running == Some(false));
}
/// The buttons that start a game wait for the server.
fn ready(on: bool) {
    for id in ["deploy", "versus", "king", "go"] {
        let _ = el(id).toggle_attribute_with_force("disabled", !on);
    }
}
/// The closest zoom that still shows everyone who matters, for a screen that shows
/// `view` at a zoom of one. Enemies nearby matter wherever they are, so nobody creeps
/// up from behind. Farther away only the nearest one does, and with nobody around it
/// helps to see far.
fn framing(s: &State, me: &Player, view: V) -> f32 {
    const NEAR: f32 = 16.;
    let foes = s.players.iter().filter(|a| {
        a.id != me.id
            && a.dead == 0
            && !a.aboard
            && !a.role.is_target()
            && (s.hill || a.team != me.team)
    });
    let mut nearest = (f32::MAX, WIDE);
    let mut all = CLOSE;
    for a in foes {
        let far = (a.p - me.p).len();
        let tall = if a.tough() { a.role.figure().tall } else { 1. };
        let fits = [0., tall]
            .map(|h| {
                let q = screen(a.p - me.p, a.height - me.height + h);
                // Leave room for the score, the health and the weapons.
                (view.0 * 0.44 / q.0.abs().max(0.1)).min(view.1 * 0.38 / q.1.abs().max(0.1))
            })
            .into_iter()
            .fold(CLOSE, f32::min);
        if far < nearest.0 {
            nearest = (far, fits);
        }
        // Fades in, so that someone at the edge does not make the picture jump.
        let matters = ((NEAR + 4. - far) / 4.).clamp(0., 1.);
        all = all.min(CLOSE + (fits - CLOSE) * matters);
    }
    all.min(nearest.1).clamp(WIDE, CLOSE)
}
/// How far the camera moves in and out by itself.
const WIDE: f32 = 0.74;
const CLOSE: f32 = 1.3;
/// The zoom a moment later. Backing off is quick, because something is coming. Moving in
/// is slow and waits a little, so the picture does not pump.
fn breathe(now: f32, want: f32, calm: &mut f32, dt: f32) -> f32 {
    *calm = if want > now * 1.03 { *calm + dt } else { 0. };
    let rate = if want < now {
        2.2
    } else if *calm > 0.8 {
        0.7
    } else {
        0.
    };
    now + (want - now) * (1. - (-rate * dt).exp())
}
#[test]
fn the_camera_shows_whoever_is_near_even_behind() {
    let view = V(40., 23.);
    let me = Player {
        id: 1,
        ..Default::default()
    };
    let mut s = State::default();
    let foe = |x: f32, y: f32| Player {
        id: 2,
        team: 1,
        p: unproject(V(x, y)),
        ..Default::default()
    };
    assert_eq!(framing(&s, &me, view), WIDE, "nobody around");
    s.players = vec![me.clone(), foe(3., 1.)];
    let duel = framing(&s, &me, view);
    assert_eq!(duel, CLOSE);
    // Somebody else comes up from behind.
    s.players.push(foe(-2., 9.5));
    let both = framing(&s, &me, view);
    assert!(both < duel && 9.5 * both < view.1 * 0.5, "{both}");
    s.players[2].dead = 1;
    assert_eq!(framing(&s, &me, view), CLOSE);
    s.players[2] = foe(2., 1.);
    s.players[2].team = 0;
    s.players[1] = foe(19., 0.);
    assert!(framing(&s, &me, view) < 1., "a friend is no threat");
    // Nothing jumps as someone walks up.
    let mut last = None;
    for n in 0..400 {
        s.players[1] = foe(0., 30. - n as f32 * 0.07);
        let z = framing(&s, &me, view);
        assert!(last.is_none_or(|l: f32| (z - l).abs() < 0.05), "{n}");
        last = Some(z);
    }
}
#[test]
fn the_camera_backs_off_faster_than_it_moves_in() {
    let (mut out, mut into, mut calm) = (CLOSE, WIDE, 0.);
    for _ in 0..30 {
        out = breathe(out, WIDE, &mut calm, 1. / 30.);
    }
    for _ in 0..30 {
        into = breathe(into, CLOSE, &mut calm, 1. / 30.);
    }
    assert!(CLOSE - out > 4. * (into - WIDE));
    for _ in 0..300 {
        into = breathe(into, CLOSE, &mut calm, 1. / 30.);
    }
    assert!(CLOSE - into < 0.05);
}
/// How far up the screen to look so that a boss close by is not behind the score.
/// Never so far that the player loses sight of what is below. Up is negative.
fn lean(s: &State, me: &Player, tall: f32) -> f32 {
    let bosses = s.players.iter().filter(|b| b.role.is_boss() && b.dead == 0);
    let near = bosses
        .filter(|b| (b.p - me.p).len() < 15.)
        .min_by(|a, b| (a.p - me.p).len().total_cmp(&(b.p - me.p).len()));
    near.map_or(0., |b| {
        let top = screen(b.p - me.p, b.height + b.role.figure().tall).1;
        (top + tall * 0.3).clamp(-tall * 0.22, 0.)
    })
}
#[test]
fn the_camera_leans_towards_a_boss_above_only() {
    let me = Player::default();
    let mut s = State::default();
    assert_eq!(lean(&s, &me, 20.), 0.);
    s.players.push(Player {
        role: Role::Boss(Level::Zoo),
        p: unproject(V(0., -7.)),
        ..Default::default()
    });
    assert!(lean(&s, &me, 20.) < -1. && lean(&s, &me, 20.) >= -4.4);
    s.players[0].p = unproject(V(0., 7.));
    assert_eq!(lean(&s, &me, 20.), 0.);
    s.players[0].p = V(40., 0.);
    assert_eq!(lean(&s, &me, 20.), 0.);
}
/// What the action in a campaign is called when it changes.
fn cue(c: &Coop, level: Level) -> Option<String> {
    let here = stage(level);
    Some(match c.phase {
        Phase::Gather => return None,
        Phase::Wave if here.first > 1 && c.wave == here.first => format!("{}!", level.name()),
        Phase::Wave => format!("Wave {}", c.wave + 1 - here.first),
        Phase::Objective => here.cue.into(),
        Phase::Boss => format!("{}!", here.boss.name),
        Phase::Moving => "To the Capitol!".into(),
        Phase::Won => format!("{} is free!", level.name()),
    })
}
/// The waiting room: story, invite code, who is here and the start button.
fn camp(s: &State, c: &Coop, me: u32, link: &str, touch: bool) -> String {
    let squad: Vec<_> = s.players.iter().filter(|p| !p.bot).collect();
    let names: Vec<_> = squad.iter().map(|p| p.name.as_str()).collect();
    let host = squad
        .iter()
        .find(|p| p.id == c.host)
        .map_or("the host", |p| &p.name);
    let start = if c.host == me {
        let key = if touch { "" } else { " <strong>ENTER</strong>" };
        format!(
            "<div class=go><button type=button data-stage={} aria-label='Previous stage'>‹</button><button type=button id=begin>START{key}</button><button type=button data-stage={} aria-label='Next stage'>›</button></div>",
            (c.stage + CAMPAIGN.len() - 1) % CAMPAIGN.len(),
            (c.stage + 1) % CAMPAIGN.len()
        )
    } else {
        format!("<p class=wait>Waiting for {host} to start</p>")
    };
    format!(
        "<small>Stage {} of {}</small><h2>{}</h2><p>{}</p>\
         <div class=code><small>Invite code</small><b>{}</b><span>{link}</span><button type=button data-copy>COPY LINK</button></div>\
         <p>{} of {SQUAD} here: {}. Friends can also join later.</p>{start}",
        c.stage + 1,
        CAMPAIGN.len(),
        s.level.name(),
        stage(s.level).story,
        c.code,
        names.len(),
        names.join(", ")
    )
}
/// Open campaigns for the title screen.
fn listings(list: &[Listing]) -> String {
    if list.is_empty() {
        return "<p>No open campaigns right now. Start one and share the code.</p>".into();
    }
    let mut out = String::new();
    for l in list {
        let full = l.players >= SQUAD;
        let _ = write!(
            out,
            "<div><span><b>{}</b>{} · {} · {}/{SQUAD}{}</span><button type=button data-code='{}'{}>{}</button></div>",
            l.code,
            l.host,
            l.stage,
            l.players,
            if l.waiting {
                " · waiting"
            } else {
                " · playing"
            },
            l.code,
            if full { " disabled" } else { "" },
            if full { "FULL" } else { "JOIN" }
        );
    }
    out
}
fn now() -> f32 {
    win().performance().unwrap().now() as f32 / 1000.
}
fn rgb(k: u32) -> String {
    format!("#{k:06x}")
}
fn clock(n: u32) -> String {
    let t = n.div_ceil(HZ);
    format!("{:02}:{:02}", t / 60, t % 60)
}
/// Invincibility left: whole seconds, percent of what it began with, and a class near the end.
fn shield(left: u32, full: u32) -> (u32, u32, &'static str) {
    let low = if left <= 2 * HZ { " low" } else { "" };
    (left.div_ceil(HZ), left * 100 / full.max(left).max(1), low)
}
#[test]
fn the_invincibility_countdown_ends_at_one_and_warns_first() {
    assert_eq!(shield(FRESH, FRESH), (5, 100, ""));
    assert_eq!(shield(FRESH / 2, FRESH), (3, 50, ""));
    assert_eq!(shield(2 * HZ, FRESH), (2, 40, " low"));
    assert_eq!(shield(1, FRESH), (1, 0, " low"));
    assert_eq!(shield(INVINCIBLE, 0), (30, 100, ""), "joined halfway");
}
// Reuse labels. Only their transforms need to change between snapshots.
#[derive(Default)]
struct Labels {
    nodes: Vec<Label>,
    used: usize,
}
struct Label {
    node: HtmlElement,
    text: String,
    color: u32,
    /// Tenths of a pixel. None while out of sight.
    at: Option<(i32, i32)>,
}
impl Labels {
    fn show(&mut self, q: V, color: u32, name: &str, vitals: Option<(i32, i32)>) {
        if self.nodes.len() == self.used {
            let node: HtmlElement = win()
                .document()
                .unwrap()
                .create_element("div")
                .unwrap()
                .unchecked_into();
            node.set_class_name("mark");
            el("markers").append_child(&node).unwrap();
            self.nodes.push(Label {
                node,
                text: String::new(),
                color: 0,
                at: None,
            });
        }
        let label = &mut self.nodes[self.used];
        self.used += 1;
        // Every call into the page costs more than all the arithmetic here.
        let at = ((q.0 * 10.).round() as i32, (q.1 * 10.).round() as i32);
        if label.at != Some(at) {
            let _ = label.node.style().set_property(
                "transform",
                &format!(
                    "translate3d({:.1}px,{:.1}px,0) translate(-50%,-100%)",
                    q.0, q.1
                ),
            );
            label.at = Some(at);
        }
        if label.color != color {
            let _ = label.node.style().set_property("color", &rgb(color));
            label.color = color
        }
        let text = if let Some((armor, hp)) = vitals {
            let shield = if armor > 0 {
                format!(
                    "<span class='shield'><i style='width:{}%'></i></span>",
                    armor.min(100)
                )
            } else {
                String::new()
            };
            format!("{name}{shield}<span class='health'><i style='width:{hp}%'></i></span>")
        } else {
            name.to_string()
        };
        if label.text != text {
            label.node.set_inner_html(&text);
            label.text = text
        }
    }
    fn finish(&mut self) {
        for label in &mut self.nodes[self.used..] {
            if label.at.take().is_some() {
                let _ = label
                    .node
                    .style()
                    .set_property("transform", "translateX(-500px)");
            }
        }
        self.used = 0;
    }
}
// Stable ID order survives roster swaps when players join or disconnect.
fn follow(s: &State, me: u32, current: Option<u32>, direction: i8) -> Option<u32> {
    if !s.hill || s.pause > 0 || !s.players.iter().any(|p| p.id == me && p.dead > 0) {
        return None;
    }
    let mut alive = s
        .players
        .iter()
        .filter(|p| p.dead == 0)
        .map(|p| p.id)
        .collect::<Vec<_>>();
    alive.sort_unstable();
    if alive.is_empty() {
        return None;
    }
    let i = match current.map(|id| alive.binary_search(&id)) {
        None => 0,
        Some(Ok(i)) if direction < 0 => (i + alive.len() - 1) % alive.len(),
        Some(Ok(i)) if direction > 0 => (i + 1) % alive.len(),
        Some(Ok(i)) => i,
        Some(Err(i)) => i % alive.len(),
    };
    Some(alive[i])
}
#[test]
fn spectator_cycles_survivors_and_handles_roster_changes() {
    let mut s = State {
        hill: true,
        ..Default::default()
    };
    for id in [7, 2, 6, 4, 1] {
        s.players.push(Player {
            id,
            dead: u32::from(id == 2 || id == 6),
            ..Default::default()
        });
    }
    assert_eq!(follow(&s, 2, None, 0), Some(1));
    assert_eq!(follow(&s, 2, Some(1), -1), Some(7));
    assert_eq!(follow(&s, 2, Some(7), 1), Some(1));
    assert_eq!(follow(&s, 2, Some(4), 1), Some(7));
    assert_eq!(follow(&s, 1, None, 0), None);
    s.players.retain(|p| p.id != 4);
    assert_eq!(follow(&s, 2, Some(4), 0), Some(7));
    s.players[0].dead = 1;
    assert_eq!(follow(&s, 2, Some(7), 0), Some(1));
    assert_eq!(follow(&s, 2, Some(1), 1), Some(1));
    s.pause = 1;
    assert_eq!(follow(&s, 2, Some(1), 0), None);
    s.pause = 0;
    s.hill = false;
    assert_eq!(follow(&s, 2, None, 0), None);
}
/// Count a whole volley once, even when its pieces arrive over several ticks.
fn casts<'a>(
    was: &'a State,
    next: &'a State,
    listener: &'a Player,
) -> impl Iterator<Item = &'a Shot> {
    next.shots.iter().enumerate().filter_map(move |(i, b)| {
        signature(b.kind)?;
        if b.owner != listener.id && (b.p - listener.p).len() > 24. {
            return None;
        }
        let seen = was
            .shots
            .iter()
            .chain(&next.shots[..i])
            .any(|x| x.owner == b.owner && signature(x.kind).is_some());
        (!seen).then_some(b)
    })
}

fn landing(b: &Shot, elapsed: u32, at: V) -> Option<f32> {
    if b.kind != ROCKET || b.time > b.after || b.after - b.time >= elapsed {
        return None;
    }
    let strength = 64. * (1. - (b.end - at).len() / 34.);
    (strength > 0.).then_some(strength)
}

#[test]
fn a_volley_has_one_call_and_one_landing_even_across_skipped_ticks() {
    let listener = Player {
        id: 1,
        ..Default::default()
    };
    let shot = Shot {
        kind: BRAIN,
        owner: 2,
        ..Default::default()
    };
    let mut next = State {
        shots: vec![shot; 8],
        ..Default::default()
    };
    next.shots.push(Shot {
        owner: 3,
        p: V(40., 0.),
        ..shot
    });
    next.shots.push(Shot {
        owner: 1,
        kind: FACT,
        ..shot
    });
    assert_eq!(
        casts(&State::default(), &next, &listener)
            .map(|b| b.owner)
            .collect::<Vec<_>>(),
        [2, 1]
    );
    assert_eq!(casts(&next, &next, &listener).count(), 0);
    let mut b = Shot {
        kind: ROCKET,
        after: WRECKAGE,
        time: WRECKAGE + 1,
        ..shot
    };
    assert_eq!(landing(&b, 3, V::default()), None);
    b.time -= 2;
    assert_eq!(landing(&b, 3, V::default()), Some(64.));
    assert_eq!(landing(&b, 3, V(17., 0.)), Some(32.));
    assert_eq!(landing(&b, 3, V(40., 0.)), None);
    assert_eq!(landing(&b, 1, V::default()), None);
}

#[derive(Default)]
struct Client {
    pick: pick::Pick,
    watching: Option<u32>,
    preview: Option<Level>,
    hill: bool,
    id: u32,
    s: State,
    from: Vec<(u32, V, f32)>,
    shells: Vec<Shell>,
    stains: Vec<Stain>,
    trails: Vec<Trail>,
    mists: Vec<Mist>,
    /// What the radar shows: arena, size and how much of it is gone.
    charted: Option<(Level, bool, usize)>,
    walls: Vec<Cover>,
    touch: touch::Touch,
    guide: guide::Guide,
    /// Words on the jet button.
    lift: &'static str,
    master: Option<DynamicsCompressorNode>,
    received: f32,
    keys: HashSet<String>,
    mouse: V,
    fire: bool,
    slot: u8,
    last: f32,
    manual: bool,
    zoom: f32,
    /// Wheel travel so far and when it last moved, then when it last changed weapons.
    wheeled: (f32, f32),
    swapped: f32,
    /// How far the camera has moved up to show a boss, and when.
    leaned: (f32, f32),
    /// The zoom the camera chose by itself, and how long it has wanted to move in.
    auto: (f32, f32),
    /// The champion to play, from `HEROES`, counted from one.
    hero: u8,
    muted: bool,
    /// Tried to start the sound already.
    deaf: bool,
    audio: Option<AudioContext>,
    bank: Option<sound::Bank>,
    labels: Labels,
    radar_at: f32,
    scale: f32,
    prev_frame: f32,
    pace: pace::Pace,
    /// Frames drawn so far, to spread out work that can wait.
    frames: u32,
    /// A boss fell, and nobody has started the next stage yet.
    triumph: bool,
    /// Who carries the labels for a weakness and for a hit from behind, and until when.
    tags: [(u32, f32); 2],
    /// Who the row of champions was last drawn for, while you are down or dead.
    again: Option<u8>,
    cam: V,
    span: V,
    wh: V,
    online: bool,
    // Only in this tab, even when a friend opens a copy of the invite.
    ticket: Option<String>,
    leaving: bool,
    /// The connection worked once and then broke.
    dropped: bool,
    click: bool,
    special: bool,
    last_rack: String,
    meter: Option<(u8, u8, bool)>,
    music: Option<music::Deck>,
    quiet: bool,
    kick: f32,
    kick_start: f32,
    kick_duration: f32,
    no_shake: bool,
    /// Motion blur. Off from the start for whoever asked their system for less motion.
    no_blur: bool,
    prev_hp: i32,
    /// Streak and star time in the last snapshot, to announce changes once.
    prev_streak: u32,
    prev_power: u32,
    /// How much invincibility the current spell began with.
    full_power: u32,
    prev_deaths: u32,
    jokes: voice::Jokes,
    /// The last death got the long shout.
    faaah: u32,
    quips: voice::Jokes,
    /// When the last kill was, and when these jokes were last told.
    last_kill: Option<u32>,
    quipped: voice::Rest,
    burned: voice::Rest,
    /// When a move was last announced.
    announced: voice::Rest,
    /// When you last used your own.
    cast_at: Option<u32>,
    announcer: Option<voice::Announcer>,
    cast: Option<voice::Cast>,
    villain: voice::Villain,
    boasts: voice::Boasts,
    last_hud: String,
    last_camp: String,
    /// The stage on the open map, and the one the squad was at a moment ago.
    stop: Option<usize>,
    was_at: Option<usize>,
    atlas: route::Atlas,
    /// Finished campaigns, and the comparison to show while the last one is celebrated.
    runs: Vec<Run>,
    debrief: Option<String>,
    /// The front page on show after the last stage, and whether they were skipped.
    page: Option<usize>,
    skipped: bool,
    /// Where friends can open this campaign.
    link: String,
}
/// The page and the server speak different versions.
fn outdated() {
    html("net", "SERVER UPDATE REQUIRED");
    ready(false);
}

#[test]
fn snapshots_survive_the_wire() {
    let mut s = State {
        tick: 42,
        players: vec![Player {
            p: V(-3.55429, 21.95938),
            ..Default::default()
        }],
        ..Default::default()
    };
    let first = serde_json::to_vec(&s).unwrap();
    s.tick = 44;
    let second = serde_json::to_vec(&s).unwrap();
    let mut wire = wire::Reader::default();
    let mut read =
        |frame: Vec<u8>| -> State { serde_json::from_slice(&wire.read(&frame).unwrap()).unwrap() };
    assert_eq!(read(wire::key(&first, 1)).tick, 42);
    let next = read(wire::Writer::new(&first, 1).diff(&second));
    assert_eq!(next.tick, 44);
    let p = next.players[0].p;
    assert_eq!((p.0, p.1), (-3.55, 21.96));
}

#[test]
fn a_returning_tab_ignores_the_arena_even_with_the_same_player_id() {
    let mut tab = Client {
        id: 1,
        online: true,
        ..Default::default()
    };
    tab.receive("ticket:ELK:example".into());
    let mut frame = State {
        players: vec![Player {
            id: 1,
            ..Default::default()
        }],
        ..Default::default()
    };
    assert!(!tab.accepts(&frame));
    frame.coop = Some(Coop {
        code: "ELK".into(),
        ..Default::default()
    });
    assert!(tab.accepts(&frame));
    tab.online = false;
    assert!(!tab.accepts(&frame));
    assert!(Client::default().ticket.is_none());
}

impl Client {
    fn accepts(&self, next: &State) -> bool {
        self.online
            && self.ticket.as_ref().is_none_or(|ticket| {
                let code = ticket.split_once(':').map(|(code, _)| code);
                next.coop
                    .as_ref()
                    .is_some_and(|c| Some(c.code.as_str()) == code)
            })
    }

    fn tone(&self, f: f32, d: f64) {
        if self.muted {
            return;
        }
        if let (Some(ctx), Some(master)) = (&self.audio, &self.master) {
            let o = ctx.create_oscillator().unwrap();
            let gain = ctx.create_gain().unwrap();
            let t = ctx.current_time();
            o.set_type(OscillatorType::Triangle);
            o.frequency().set_value(f);
            let _ = o
                .frequency()
                .exponential_ramp_to_value_at_time(f * 0.18, t + d);
            gain.gain().set_value(0.14);
            let _ = gain.gain().exponential_ramp_to_value_at_time(0.001, t + d);
            let _ = o.connect_with_audio_node(&gain);
            let _ = gain.connect_with_audio_node(master);
            let _ = o.start();
            let _ = o.stop_with_when(t + d);
        }
    }
    /// Shows the champions, for the game that was just chosen.
    fn pick_for(&mut self, goal: pick::Goal) {
        html("go", &format!("{} <strong>❯❯</strong>", goal.call()));
        html("net", "");
        self.pick.show(goal, now());
        el("squad").set_hidden(true);
        el("home").set_hidden(true);
        el("pick").set_hidden(false);
    }
    fn leave_pick(&mut self) {
        self.pick.open = false;
        el("pick").set_hidden(true);
        el("home").set_hidden(false);
    }
    /// The campaign is over: remember how it went and compare it with the times before.
    fn finish(&mut self, run: Run) {
        if record::add(&mut self.runs, run)
            && let Ok(Some(s)) = win().local_storage()
            && let Ok(text) = serde_json::to_string(&self.runs)
        {
            let _ = s.set_item(record::KEY, &text);
        }
        self.debrief = Some(record::debrief(&self.runs));
    }
    /// Whether the name of your own move is still in the air.
    fn casting(&self, tick: u32) -> bool {
        self.cast_at
            .and_then(|t| tick.checked_sub(t))
            .is_some_and(|gap| gap < 5 * HZ / 2)
    }
    /// Let the bosses and the champions talk. True when your own champion does.
    fn converse(&mut self, next: &State) -> bool {
        if let (Some(cast), Some(ctx)) = (&mut self.cast, &self.audio) {
            cast.prepare(ctx, next.coop.as_ref().map(|_| next.level), &next.players);
        }
        let casting = self.casting(next.tick);
        let mut say = |name: &str, seat, volume| {
            if let (false, Some(cast), Some(ctx)) = (self.muted, &mut self.cast, &self.audio) {
                cast.say(ctx, name, seat, volume);
            }
        };
        if let Some(c) = &next.coop {
            let here = stage(next.level);
            let aide = |p: &Player| matches!(p.role, Role::Elite(_)) && p.dead == 0;
            let aide = next.players.iter().any(aide);
            if let Some(line) = self.villain.speak(next.level, c.phase, next.tick, aide) {
                let who = if line.starts_with("Secretary") {
                    here.elite.name
                } else {
                    here.boss.name
                };
                caption(who, voice::words(&line).unwrap_or_default());
                say(&line, 0, 1.);
            }
        } else {
            self.villain = voice::Villain::default();
        }
        let ear = next.players.iter().find(|p| p.id == self.id);
        let ear = ear.map_or(V::default(), |p| p.p);
        // Campaign crowds die in heaps.
        let gap = if next.coop.is_some() { 9 } else { 6 } * HZ;
        let heard = self.boasts.hear(
            &next.players,
            self.id,
            ear,
            next.tick,
            gap,
            js_sys::Math::random,
        );
        let Some((who, line, volume)) = heard else {
            return false;
        };
        // He is still shouting the name of his move.
        if who == self.id && casting {
            return false;
        }
        say(&line, 1, volume);
        who == self.id
    }
    /// Another champion comes on, and is remembered for the next visit.
    fn choose_hero(&mut self, n: u8) {
        if n != self.hero {
            self.pick.enter(now());
        }
        self.hero = n;
        if let Ok(Some(s)) = win().local_storage() {
            let _ = s.set_item(HERO, &n.to_string());
        }
        lineup(n);
    }
    /// The champion so many places further along, round and round.
    fn next_hero(&mut self, by: i32) {
        let n = HEROES.len() as i32;
        self.choose_hero(((i32::from(self.hero) - 1 + by).rem_euclid(n) + 1) as u8);
    }
    fn can_cast(&self) -> bool {
        self.id != 0
            && self.online
            && !self.manual
            && self.watching.is_none()
            && !self.keys.contains("Tab")
            && self.stop.is_none()
            && self.page.is_none()
            && self.s.pause == 0
            && !self
                .s
                .coop
                .as_ref()
                .is_some_and(|c| matches!(c.phase, Phase::Gather | Phase::Won))
            && self.s.players.iter().any(|p| {
                p.id == self.id
                    && p.hero != 0
                    && p.dead == 0
                    && p.down == 0
                    && !p.aboard
                    && !p.chute
            })
    }
    fn request_cast(&mut self) {
        self.special = self.can_cast();
    }
    fn take_cast(&mut self) -> bool {
        std::mem::take(&mut self.special) && self.can_cast()
    }
    /// Labels on whoever was just hit on a weakness by anybody, or in the back by you.
    fn tag(&mut self, next: &State) {
        let t = now();
        let find = |s: &State, id| s.players.iter().find(|p| p.id == id).cloned();
        let sure = |s: &State| find(s, self.id).map_or(0, |p| p.confirm);
        let mine = self.id != 0 && sure(next) > sure(&self.s);
        for n in 0..TAGS.len() {
            // One at a time, long enough to read.
            if t < self.tags[n].1 - 0.25 {
                continue;
            }
            let tick = |p: &Player| if n == 0 { p.weak } else { p.back };
            let new = next.players.iter().find(|p| {
                let old = self.s.players.iter().find(|q| q.id == p.id);
                tick(p) > old.map_or(0, tick) && (n == 0 || mine)
            });
            let Some(p) = new else { continue };
            self.tags[n] = (p.id, t + 1.1);
            let e = el(TAGS[n]);
            let text = match p.role {
                Role::Boss(l) if n == 0 => {
                    format!("{}<small>double damage</small>", stage(l).weakness.1)
                }
                _ => "FROM BEHIND<small>+50% damage</small>".to_owned(),
            };
            e.set_inner_html(&text);
            e.set_class_name(if e.class_name() == "a" { "b" } else { "a" });
            if n == 0 && mine && self.kick < 5. {
                (self.kick, self.kick_start, self.kick_duration) = (5., t, 0.3);
            }
        }
    }
    /// Whether another champion can take over when this one dies.
    fn mortal(&self) -> bool {
        self.id != 0
            && self.watching.is_none()
            && self
                .s
                .coop
                .as_ref()
                .is_some_and(|c| matches!(c.phase, Phase::Wave | Phase::Objective | Phase::Boss))
            && (self.s.players.iter()).any(|p| p.id == self.id && (p.dead > 0 || p.down > 0))
    }
    /// The row of champions to come back as.
    fn offer_heroes(&mut self, me: Option<&Player>) {
        let offer = me.filter(|_| self.mortal()).map(|_| self.hero);
        if self.again == offer {
            return;
        }
        self.again = offer;
        el("again").set_hidden(offer.is_none());
        if let Some(n) = offer {
            let row = format!("<b>Come back as</b><div class=heroes>{}</div>", cards(n));
            html("again", &row);
        }
    }
    /// The browser's sound system and the effects. It stays asleep until the player
    /// touches something, which `enter` waits for.
    fn tune_up(&mut self) {
        if self.audio.is_none() {
            if std::mem::replace(&mut self.deaf, true) {
                return;
            }
            let Ok(ctx) = AudioContext::new() else { return };
            // Many shots at once would clip, so everything passes one limiter.
            if let Ok(master) = ctx.create_dynamics_compressor() {
                master.threshold().set_value(-9.);
                master.ratio().set_value(12.);
                master.attack().set_value(0.002);
                master.release().set_value(0.12);
                let _ = master.connect_with_audio_node(&ctx.destination());
                self.master = Some(master);
                self.audio = Some(ctx);
            }
        } else if let (None, Some(ctx)) = (&self.bank, &self.audio) {
            self.bank = sound::Bank::new(ctx);
        }
    }
    // Keep the meter mounted across score and ammo changes so it only pops once.
    fn show_meter(&mut self, p: Option<&Player>) {
        let meter = p
            .filter(|p| {
                self.watching.is_none()
                    && p.dead == 0
                    && (1..=MOVES.len()).contains(&(p.hero as usize))
            })
            .map(|p| (p.hero, p.charge, p.act > 0));
        if self.meter == meter {
            return;
        }
        let previous = std::mem::replace(&mut self.meter, meter);
        let e = el("special");
        e.set_hidden(meter.is_none());
        if let Some((hero, charge, active)) = meter {
            let name = MOVES[hero as usize - 1].name;
            e.set_class_name(if active {
                "casting"
            } else if charge == READY {
                "charged"
            } else {
                ""
            });
            let _ = e.style().set_property("--charge", &format!("{charge}%"));
            let _ = e.set_attribute("aria-label", &format!("{name} {charge}%"));
            if previous.is_none_or(|old| old.0 != hero) {
                html(
                    "special",
                    &format!(
                        "<b>Q</b>{}<span>{name}</span>",
                        icon((MOVE + hero) as usize)
                    ),
                );
            }
        }
    }
    fn manual(&mut self, v: bool) {
        self.special = false;
        self.manual = v;
        self.keys.clear();
        self.fire = false;
        self.click = false;
        self.touch.release();
        self.settings();
        el("leave").set_hidden(self.id == 0);
        el("manual").set_hidden(!v);
        win()
            .document()
            .unwrap()
            .body()
            .unwrap()
            .set_class_name(if self.id > 0 && !v {
                "playing"
            } else if self.id > 0 {
                "paused"
            } else {
                ""
            });
    }
    /// Label the switches in the field manual.
    fn settings(&self) {
        for (id, name, on) in [
            ("setMusic", "Music", !self.quiet && !self.muted),
            ("setSound", "Sound", !self.muted),
            ("setShake", "Shake", !self.no_shake),
            ("setBlur", "Blur", !self.no_blur),
        ] {
            html(id, &format!("{name} {}", if on { "on" } else { "off" }));
            el(id).set_class_name(if on { "" } else { "off" });
        }
    }
    /// Fingers and mice need different layouts and instructions.
    fn fingers(&mut self, on: bool) {
        if self.touch.on != on {
            self.touch.on = on;
            self.touch.release();
            root().set_class_name(if on { "touch" } else { "" });
        }
    }
    /// A finger landed on the arena or on part of the HUD.
    fn press(&mut self, e: &PointerEvent) {
        if self.id == 0 || self.manual {
            return;
        }
        if !self.online {
            return;
        }
        let part = |name: &str| {
            e.target()
                .and_then(|t| t.dyn_into::<Element>().ok())
                .and_then(|t| t.closest(&format!("[{name}]")).ok().flatten())
                .and_then(|t| t.get_attribute(name))
        };
        if let Some(slot) = part("data-slot").and_then(|n| n.parse().ok()) {
            self.slot = slot;
        } else if let Some(way) = part("data-follow").and_then(|n| n.parse().ok()) {
            let id = follow(&self.s, self.id, self.watching, way);
            self.watch(id);
        } else if part("data-standings").is_some() {
            if !self.keys.remove("Tab") {
                self.keys.insert("Tab".into());
            }
        } else if self.keys.remove("Tab") {
            // A tap anywhere closes the standings.
        } else {
            let at = V(e.client_x() as f32, e.client_y() as f32);
            if self.s.coop.is_some() && guide::on_radar(at) {
                self.touch.map = Some(e.pointer_id());
                return;
            }
            self.touch
                .press(e.pointer_id(), at, at.0 < self.wh.0 * 0.5, now());
        }
    }
    /// One notch of the wheel is one weapon. A trackpad sends many small steps, so
    /// they add up first, and a swipe that keeps rolling does not run through them all.
    fn scroll(&mut self, by: f32) {
        let t = now();
        if t - self.wheeled.1 > 0.25 || by * self.wheeled.0 < 0. {
            self.wheeled.0 = 0.;
        }
        self.wheeled = (self.wheeled.0 + by, t);
        if self.wheeled.0.abs() < 40. || t - self.swapped < 0.09 {
            return;
        }
        let step = if self.wheeled.0 > 0. { 1 } else { -1 };
        self.wheeled.0 = 0.;
        self.swapped = t;
        if let Some(p) = self.s.players.iter().find(|p| p.id == self.id) {
            self.slot = p.cycle(self.slot, step);
        }
    }
    fn zoom_by(&mut self, k: f32) {
        self.zoom = (self.zoom * k).clamp(if self.touch.on { 0.6 } else { 0.8 }, 2.3);
    }
    /// How far a thumb pushes a stick, in pixels.
    fn travel(&self) -> f32 {
        (self.wh.0.min(self.wh.1) * 0.13).clamp(44., 76.)
    }
    /// Put the sticks under the thumbs and name what the jet button does.
    fn controls(&mut self, p: &Player) {
        if p.chute || p.dead > 0 || p.down > 0 || p.fuel == 0 {
            self.touch.jet = false;
        }
        let lift = if self.watching.is_some() || p.dead > 0 {
            ""
        } else if p.aboard {
            "JUMP"
        } else if self.touch.jet {
            "LAND"
        } else {
            "FLY"
        };
        if self.lift != lift {
            self.lift = lift;
            html("jet", lift);
            el("jet").set_class_name(match lift {
                "" => "gone",
                "LAND" => "lit",
                _ => "",
            });
        }
        let travel = self.travel();
        for (id, stick) in [("walk", &self.touch.walk), ("aim", &self.touch.aim)] {
            let held = stick.finger.is_some();
            el(id).set_class_name(if held { "stick held" } else { "stick" });
            let knob = stick.pull * travel;
            let place = if held {
                format!(
                    "left:{}px;top:{}px;bottom:auto;right:auto;",
                    stick.at.0, stick.at.1
                )
            } else {
                String::new()
            };
            let _ = el(id).set_attribute(
                "style",
                &format!("{place}--r:{travel}px;--x:{}px;--y:{}px", knob.0, knob.1),
            );
        }
    }
    fn watch(&mut self, id: Option<u32>) {
        if self.watching != id {
            self.watching = id;
            self.special = false;
            self.radar_at = 0.;
            self.prev_hp = 0;
            self.click = false;
        }
    }
    fn receive(&mut self, data: String) {
        if let Some(ticket) = data.strip_prefix("ticket:") {
            self.ticket = Some(ticket.to_owned());
            return;
        }
        if let Some(v) = data.strip_prefix("stains:") {
            if !self.online {
                return;
            }
            if let Ok(marks) = serde_json::from_str::<Vec<Stain>>(v) {
                self.stains.extend(marks);
            }
            return;
        }
        if let Some(v) = data.strip_prefix("id:") {
            self.id = v.parse().unwrap();
            self.online = true;
            self.received = now();
            html("net", "");
            self.leave_pick();
            self.manual(false);
            self.tone(780., 0.18);
            return;
        }
        if let Some(v) = data.strip_prefix("rooms:") {
            let list: Vec<Listing> = serde_json::from_str(v).unwrap_or_default();
            html("open", &listings(&list));
            let count = if list.is_empty() {
                String::new()
            } else {
                format!(" · {} open now", list.len())
            };
            let best = record::best(&self.runs).map_or(String::new(), |r| {
                format!(" · your best {}", record::grouped(r.points))
            });
            html(
                "squadUp",
                &format!(
                    "Take Denver back · 1 to {SQUAD} players · {} stages{count}{best}",
                    CAMPAIGN.len()
                ),
            );
            return;
        }
        if let Some(v) = data.strip_prefix("room:") {
            let (code, lan) = v.split_once(' ').unwrap_or((v, ""));
            let at = win().location();
            // Friends cannot open "localhost", so give them the network address.
            let here = at.hostname().unwrap_or_default();
            let local = matches!(here.as_str(), "localhost" | "127.0.0.1" | "[::1]");
            let base = if local && !lan.is_empty() {
                lan.to_owned()
            } else {
                at.origin().unwrap_or_default()
            };
            self.link = format!("{}/#{code}", base.trim_start_matches("http://"));
            html(
                "invite",
                &format!("Invite code <b>{code}</b> · {}", self.link),
            );
            // The invite is public. Only the ticket can bring a player back.
            let _ = at.set_hash(code);
            el("squad").set_hidden(true);
            self.s = State {
                level: self.s.level,
                ..Default::default()
            };
            self.stains.clear();
            self.shells.clear();
            self.trails.clear();
            self.mists.clear();
            return;
        }
        if self.ticket.is_some() && matches!(data.as_str(), "gone" | "full") {
            let why = if data == "full" {
                "Your campaign is full. Ask your squad to make room."
            } else {
                "Your campaign has ended."
            };
            // The server may have been updated, so start over with a fresh page.
            self.leaving = true;
            if let Ok(Some(s)) = win().session_storage() {
                let _ = s.set_item(FAREWELL, why);
            }
            let _ = win().location().set_hash("");
            let _ = win().location().reload();
            return;
        }
        if let Some(why) = match data.as_str() {
            "full" => Some("That match is full"),
            "nocode" => Some("No campaign has that code"),
            "busy" => Some("The server has no room for another campaign"),
            _ => None,
        } {
            // Back to where the choice was made.
            let coop = self.pick.goal != pick::Goal::Arena;
            self.leave_pick();
            el("squad").set_hidden(!coop);
            html(if coop { "squadNote" } else { "net" }, why);
            ready(true);
            return;
        }
        let Ok(next) = serde_json::from_str(&data) else {
            if data != "{}" {
                outdated();
            }
            return;
        };
        if self.accepts(&next) {
            self.apply_snapshot(next);
        }
    }

    fn apply_snapshot(&mut self, mut next: State) {
        // Another player's star is none of our business.
        next.drops.retain(|d| d.owner == 0 || d.owner == self.id);
        self.watch(follow(&next, self.id, self.watching, 0));
        let focus = self.watching.unwrap_or(self.id);
        self.from = self
            .s
            .players
            .iter()
            .map(|p| (p.id, p.p, p.height))
            .collect();
        let time = now();
        if next.tick < self.s.tick {
            self.shells.clear();
            self.stains.clear();
            self.trails.clear();
            self.mists.clear();
        }
        track_mist(&mut self.mists, &self.s, &next, time);
        if let Some(c) = &next.coop {
            let was = self.s.coop.as_ref().map(|c| (c.phase, c.wave));
            // Whoever joins midway hears about the next change.
            if was.is_some_and(|w| w != (c.phase, c.wave)) {
                if let Some(text) = cue(c, next.level) {
                    shout(&text, 6);
                    // Winning has a tune of its own.
                    if c.phase != Phase::Won {
                        self.tone(520., 0.4);
                    }
                }
            }
        }
        self.triumph = next.coop.as_ref().is_some_and(|c| match c.phase {
            Phase::Won | Phase::Moving => true,
            Phase::Gather => self.triumph,
            _ => false,
        });
        if let (Some(_), Some(p)) = (
            &next.coop,
            next.players.iter().find(|p| p.id == self.id && p.hero != 0),
        ) {
            let was = self.s.players.iter().find(|q| q.id == p.id);
            if p.hero == LION && was.is_some_and(|q| q.hero != LION) {
                self.slot = CHAINSAW;
            }
            // A wish that death never granted.
            if p.dead == 0 && p.down == 0 && p.hero != self.hero {
                self.choose_hero(p.hero);
            }
        }
        self.tag(&next);
        let boasted = self.converse(&next);
        if let Some(p) = next.players.iter().find(|p| p.id == self.id) {
            let end = next
                .coop
                .as_ref()
                .is_some_and(|c| c.phase == Phase::Won && c.stage + 1 == CAMPAIGN.len());
            let left = next.coop.as_ref().map_or(0, |c| c.until);
            let page =
                ending::page(left.saturating_sub(next.tick)).filter(|_| end && !self.skipped);
            if page != self.page {
                self.page = page;
                el("paper").set_hidden(page.is_none());
                if let Some(n) = page {
                    el("paper").set_inner_html(&ending::paper(n, &next.players));
                    if let (false, Some(a), Some(ctx)) =
                        (self.muted, &mut self.announcer, &self.audio)
                    {
                        a.say(ctx, voice::PAPERS + n);
                    }
                }
            }
            if !end {
                self.skipped = false;
                self.debrief = None;
            } else if self.debrief.is_none() && !p.run.is_empty() {
                self.finish(p.run);
            }
            if p.dead == 0 {
                self.slot = p.usable_slot(self.slot);
            }
            let died = p.deaths > self.prev_deaths;
            let scored = p.streak > self.prev_streak;
            // Campaign crowds would wear the jokes out.
            let calm = if next.coop.is_some() { 3 } else { 1 };
            let burned =
                burned_near(&self.s, &next, p) && self.burned.over(next.tick, 4 * HZ * calm);
            let quick = scored
                && (p.streak > self.prev_streak + 1 || voice::quick(self.last_kill, next.tick));
            if scored {
                self.last_kill = Some(next.tick);
            }
            let news = if died {
                let (line, joke) = if p.hit_weapon == FLAME {
                    (voice::BURNED, "BUUUUURN!")
                } else if voice::faaah(&mut self.faaah, js_sys::Math::random()) {
                    (voice::FAAAH, "FAAAAAAAAH!")
                } else {
                    self.jokes.next(js_sys::Math::random)
                };
                obituary(joke, &verdict(&next, p));
                Some((line, String::new()))
            } else if p.power > self.prev_power.max(FRESH) {
                Some((voice::INVINCIBLE, "Invincible!".to_owned()))
            } else if burned && !(scored && p.streak % 5 == 0) {
                Some((voice::BURNED, "BUUUUURN!".to_owned()))
            } else if boasted && p.streak % 5 != 0 {
                // Your champion is talking.
                None
            } else if quick && p.streak % 5 != 0 && self.quipped.over(next.tick, 10 * HZ * calm) {
                let (line, joke) = self.quips.next(js_sys::Math::random);
                Some((line, joke.to_owned()))
            } else if scored {
                // Campaign crowds would keep the announcer shouting without a break.
                let loud = next.coop.is_none() || p.streak % 5 == 0;
                voice::line(p.streak).filter(|_| loud).map(|n| {
                    let text = match p.streak {
                        5 => "¡Vergatario!".to_owned(),
                        n => format!("{n} kills!"),
                    };
                    (n, text)
                })
            } else {
                None
            };
            if p.power > self.prev_power {
                self.full_power = p.power;
            }
            (self.prev_streak, self.prev_power) = (p.streak, p.power);
            self.prev_deaths = p.deaths;
            // Nothing but death talks over the name of your own move.
            let busy = self.casting(next.tick);
            if let Some((line, text)) = news.filter(|_| died || !busy) {
                if !died {
                    shout(&text, p.streak);
                }
                if let (false, Some(a), Some(ctx)) = (self.muted, &mut self.announcer, &self.audio)
                {
                    a.say(ctx, line);
                }
            }
        }
        track_smoke(&mut self.trails, &next, time);
        self.shells.retain(|x| x.expires > time);
        let shotgun = eject(&mut self.shells, &next, self.s.tick, time, focus);
        let rocket = next.shots.iter().any(|b| {
            b.kind == 4
                && b.owner == focus
                && next.tick.saturating_add(b.time)
                    > self
                        .s
                        .tick
                        .saturating_add(((b.end - b.p).len() * 1.4) as u32 + 2)
        });
        let amplitude = if rocket { 7. } else { 3. };
        if (shotgun || rocket)
            && !self.no_shake
            && self.kick * (1. - (time - self.kick_start) / self.kick_duration.max(0.01))
                < amplitude
        {
            self.kick = amplitude;
            self.kick_start = time;
            self.kick_duration = if rocket { 0.24 } else { 0.16 };
        }
        if focus > 0 {
            if let Some(a) = next.players.iter().find(|x| x.id == focus) {
                for b in casts(&self.s, &next, a) {
                    if b.owner == self.id {
                        shout(signature(b.kind).unwrap().name, 2);
                        self.cast_at = Some(next.tick);
                    }
                    // Yours is always announced, others only now and then.
                    let mine = b.owner == self.id;
                    if (self.announced.over(next.tick, 8 * HZ) || mine)
                        && !self.muted
                        && let Some(ctx) = &self.audio
                    {
                        if let Some(line) = voice::cast(b.kind - MOVE) {
                            if let Some(v) = &mut self.announcer {
                                v.say(ctx, line);
                            }
                        } else if let Some(c) = &mut self.cast {
                            c.say(ctx, voice::BATTLE_CRY, 1, if mine { 1. } else { 0.7 });
                        }
                    }
                }
                // Armor can take a whole hit, which still has to be felt.
                let hit = a.hurt > self.s.tick && self.s.players.iter().any(|p| p.id == focus);
                if a.hp < self.prev_hp || hit {
                    self.tone(119., 0.28);
                    // Burning has no direction, and neither has the zone.
                    let aimed = hit && a.hit_weapon != FLAME;
                    wince(aimed.then_some(a.fall * -1.));
                }
                self.prev_hp = a.hp;
                if next.tick != self.s.tick && !self.no_shake {
                    let elapsed = next.tick.saturating_sub(self.s.tick);
                    for b in &next.shots {
                        let crash = landing(b, elapsed, a.p);
                        let (amp, raid) = if let Some(amp) = crash {
                            (amp, true)
                        } else if b.kind == 7 && 14 - b.time < elapsed.min(14) {
                            let raid = b.p.0 >= RAID_RADIUS;
                            let proximity = (1. - (b.end - a.p).len() / 34.).max(0.);
                            let amp = if raid {
                                9. + 30. * proximity
                            } else {
                                1.3 + 10. * proximity
                            };
                            (amp, raid)
                        } else {
                            continue;
                        };
                        let t = now();
                        if amp
                            >= self.kick
                                * (1. - (t - self.kick_start) / self.kick_duration.max(0.01))
                        {
                            self.kick = amp;
                            self.kick_start = t;
                            self.kick_duration = match raid {
                                _ if crash.is_some() => 1.15,
                                true => 0.72,
                                false => 0.38,
                            };
                        }
                    }
                }
                if let (Some(ctx), Some(deck)) = (&self.audio, &mut self.music) {
                    let fight = next.coop.as_ref().is_some_and(|c| c.phase == Phase::Boss);
                    deck.schedule(
                        ctx,
                        if self.triumph { VICTORY } else { next.track },
                        fight.then_some(VICTORY),
                        self.muted || self.quiet,
                        next.pause > 0,
                    );
                }
                if !self.muted {
                    if let (Some(ctx), Some(bank), Some(master)) =
                        (&self.audio, &self.bank, &self.master)
                    {
                        bank.mix(ctx, master, &next, self.s.tick, a);
                        for cue in sound::cues(&self.s, &next, self.id) {
                            bank.play(ctx, master, cue);
                        }
                    }
                }
            }
        } else {
            html(
                "population",
                &format!(
                    "{} playing · {} bots",
                    next.humans(),
                    next.players.len() - next.humans()
                ),
            );
        }
        let choosing = self.id == 0 && next.humans() == 0;
        el("choose").set_hidden(!choosing);
        if !choosing {
            self.hill = next.hill;
        }
        if self.id == 0 {
            offer((!choosing).then_some(next.hill));
        }
        if !choosing {
            self.preview = None;
        }
        let shown = self.preview.unwrap_or(next.level);
        if el("district").get_attribute("data-name").as_deref() != Some(shown.name()) {
            let _ = el("district").set_attribute("data-name", shown.name());
            let area = match shown {
                Level::Coors => "20th & Blake, Denver",
                Level::RedRocks => "Morrison, Colorado",
                Level::Mall => "16th & California, Denver",
                Level::MeowWolf => "Convergence Station, Denver",
                Level::WashPark => "Washington Park, Denver",
                Level::Denver => "Downtown Denver",
                level => render::arena(level).map_or("", |a| a.area),
            };
            html(
                "district",
                &format!("<small>{area}</small><br>{}", shown.name()),
            );
            win()
                .document()
                .unwrap()
                .set_title(&format!("Denver Rumble — {}", shown.name()));
        }
        self.s = next;
        self.received = now();
    }
    fn frame(&mut self, r: &mut Render, canvas: &HtmlCanvasElement) {
        let t = now();
        #[cfg(feature = "atelier")]
        if atelier_frame(r, canvas) {
            return;
        }
        let w = win().inner_width().unwrap().as_f64().unwrap() as f32;
        let h = win().inner_height().unwrap().as_f64().unwrap() as f32;
        if w < 1. || h < 1. {
            return;
        }
        if self.id != 0 && self.s.coop.is_some() {
            self.guide.layout.measure(&self.s);
        }
        // Keep DOM text at native resolution. Adapt only the 3D framebuffer.
        let dt = t - self.prev_frame;
        self.prev_frame = t;
        self.frames = self.frames.wrapping_add(1);
        let pixels = if self.touch.on {
            1_700_000.
        } else {
            3_000_000.
        };
        let max_scale = (pixels / (w * h))
            .sqrt()
            .min(win().device_pixel_ratio() as f32)
            .min(2.);
        let old = self.scale;
        // Lower the resolution first, then drop effects.
        if self.pace.frame(dt) == pace::Verdict::Simplify {
            r.simplify();
        }
        // Phones have a battery to think of.
        r.rich(self.pace.rich() && !self.touch.on);
        self.scale = max_scale * self.pace.scale();
        if self.wh.0 != w || self.wh.1 != h || self.scale != old {
            self.wh = V(w, h);
            let k = self.scale;
            canvas.set_width((w * k) as u32);
            canvas.set_height((h * k) as u32);
        }
        // Sculpt what somebody may wear later, before it has to be there at once.
        r.rehearse(if self.id != 0 {
            0.002
        } else if self.pick.open {
            0.009
        } else {
            0.01
        });
        // Starting the sound takes a while, so do that before anybody plays.
        if self.id == 0 && self.frames >= 20 {
            self.tune_up();
        }
        if self.pick.open && self.id == 0 {
            r.studio(&self.pick.star(self.hero, self.wh, t), self.wh, t);
            return;
        }
        let fade = ((t - self.received) * 15.).clamp(0., 1.);
        let mut s = self.s.clone();
        let preview = self.preview.is_some_and(|level| level != s.level);
        if preview {
            s.level = self.preview.unwrap();
            s.shots.clear();
            s.drops.clear();
            s.players.clear();
        }
        if self.id == 0 && s.humans() == 0 {
            s.hill = self.hill;
        }
        let focus = self.watching.unwrap_or(self.id);
        let scale = s.chart();
        // Friends are always blue. Solo play and the campaign keep you on team 0.
        let mine = s.players.iter().find(|p| p.id == focus).map(|p| p.team);
        play_for(mine.filter(|_| !s.hill).unwrap_or(0));
        for p in &mut s.players {
            // In solo play, only the local player uses the blue material.
            if s.hill {
                p.team = usize::from(p.id != focus);
            }
            if let Some((_, a, h0)) = self.from.iter().find(|(id, _, _)| *id == p.id) {
                if (*a - p.p).len() < 4. {
                    p.p = *a + (p.p - *a) * fade;
                    p.height = *h0 + (p.height - *h0) * fade;
                }
            }
        }
        let me = s.players.iter().find(|p| p.id == focus);
        // A phone shows less ground, or nobody could make out the fighters.
        let close = if self.touch.on && w.min(h) < 600. {
            w.min(h) / 17.
        } else {
            (h / 23.).min(w / 30.)
        };
        let span = if let Some(a) = me.filter(|a| a.aboard || a.chute) {
            close / (1. + a.height * 0.086)
        } else if let Some(p) = me {
            let want = framing(&s, p, self.wh * (1. / close));
            self.auto.0 = breathe(self.auto.0, want, &mut self.auto.1, dt.clamp(0., 0.1));
            close * self.auto.0 * self.zoom
        } else if let Some(b) = render::scene(s.level, s.hill) {
            (h / b.reach).min(w / (b.reach * 1.3))
        } else if matches!(s.level, Level::Mall | Level::MeowWolf) {
            (h / 34.).min(w / 46.)
        } else if s.level == Level::RedRocks {
            (h / 27.).min(w / 34.)
        } else {
            (h / 17.).min(w / 22.)
        };
        let unit = s.plan().1;
        let span = if me.is_none() { span / unit } else { span };
        self.span = self.wh * (1. / span);
        let want = me.map_or(0., |p| lean(&s, p, self.span.1));
        let ease = 1. - (-3. * (t - self.leaned.1).clamp(0., 0.1)).exp();
        self.leaned = (self.leaned.0 + (want - self.leaned.0) * ease, t);
        self.cam = if let Some(p) = me {
            if s.hill && p.dead > 0 {
                s.players.iter().find(|a| a.dead == 0).map_or(p.p, |a| a.p)
            } else {
                if p.chute || p.aboard {
                    p.p + unproject(V(0., -p.height * C * 0.67))
                } else {
                    p.p + unproject(V(0., self.leaned.0))
                }
            }
        } else {
            let built = render::scene(s.level, s.hill);
            let focus = match s.level {
                _ if built.is_some() => built.unwrap().focus,
                Level::Coors => V(-1.6, -22.6),
                Level::RedRocks => V(-5.4, -27.2),
                Level::Mall => V(-3., -5.),
                Level::MeowWolf => V(-5., -4.),
                Level::WashPark => V(-4., -27.),
                Level::Denver => V(-1.35, -22.7),
                _ => V(0., 0.),
            };
            focus * unit + V((t * 0.11).cos() * 0.48, (t * 0.11).sin() * 0.4)
        };
        let mut view = self.cam;
        if self.kick > 0. {
            let age = t - self.kick_start;
            let envelope = (1. - age / self.kick_duration).max(0.);
            let shift = V((age * 119. + 0.7).sin(), (age * 94. + 1.2).sin())
                * (self.kick * envelope * envelope);
            view = view - unproject(shift * (1. / span));
            for id in ["hud", "map"] {
                let _ = el(id).style().set_property(
                    "transform",
                    &format!("translate({:.1}px,{:.1}px)", shift.0 * 0.6, shift.1 * 0.6),
                );
            }
            if envelope == 0. {
                self.kick = 0.;
            }
        }
        r.blur = !self.no_blur;
        r.frame(
            &s,
            view,
            self.span,
            t,
            ((t - self.received) * HZ as f32).clamp(0., 2.),
            focus,
            if preview { &[] } else { &self.shells },
            if preview { &[] } else { &self.stains },
            if preview { &[] } else { &self.trails },
            if preview { &[] } else { &self.mists },
        );
        let waiting = s.coop.as_ref().filter(|c| c.phase == Phase::Gather);
        let panel = match waiting {
            Some(c) if self.id != 0 && self.online => {
                camp(&s, c, self.id, &self.link, self.touch.on)
            }
            _ => String::new(),
        };
        // The map opens before every stage and shows the way from the last one.
        let stop = waiting
            .filter(|_| !panel.is_empty())
            .map(|c| c.stage % CAMPAIGN.len());
        if self.stop != stop {
            if let Some(to) = stop {
                let from = self.was_at.unwrap_or(to);
                self.atlas.open(from, to, self.stop.is_some(), t);
            } else {
                self.atlas.close();
            }
            el("route").set_hidden(stop.is_none());
            self.stop = stop;
        }
        if let (Some(_), Some(c)) = (stop, waiting) {
            let move_it = if self.touch.on {
                "drag to move, pinch to zoom"
            } else {
                "drag to move, wheel to zoom"
            };
            self.atlas.step(
                t,
                if c.host == self.id {
                    format!("Pick any stage · {move_it}")
                } else {
                    format!("The host picks the stage · {move_it}")
                },
            );
        }
        self.was_at = s.coop.as_ref().map(|c| c.stage % CAMPAIGN.len());
        if self.last_camp != panel {
            el("camp").set_hidden(panel.is_empty());
            html("camp", &panel);
            self.last_camp = panel;
        }
        self.show_meter(me);
        self.offer_heroes(me);
        self.bearings(&s, me, view, span, t);
        let Some(p) = me else { return };
        let gone = s.wrecks.iter().filter(|w| w.gone()).count();
        let chart_of = Some((s.level, s.hill, gone));
        if self.charted != chart_of {
            self.walls = s.walls();
        }
        if self.touch.on {
            self.controls(p);
            let aim = self.touch.target(&s, &self.walls, p, self.slot);
            self.mouse = screen(aim - view, 0.86) * span + self.wh * 0.5;
        }
        if t >= self.radar_at {
            self.radar_at = t + 0.16;
            if self.charted != chart_of {
                self.charted = chart_of;
                html(
                    "map",
                    &format!(
                        "<svg class=radar viewBox='-43 -33 86 66'><g transform='matrix(.8 -.453 .6 .604 0 0)'>{}</g><g id=blips></g><g id=objectives></g><g id=heading></g></svg>",
                        chart(&s)
                    ),
                );
            }
            let mut radar = String::new();
            if s.hill {
                let r = s.zone() * (1. / scale);
                let _ = write!(
                    radar,
                    "<rect transform='matrix(.8 -.453 .6 .604 0 0)' x='{}' y='{}' width='{}' height='{}' fill='#5dffdf22' stroke='#5dffdf' stroke-width='1.1'/>",
                    -r.0,
                    -r.1,
                    2. * r.0,
                    2. * r.1
                );
            }
            // Frame the part of the arena that is on screen.
            let eye = screen(self.cam * (1. / scale), 0.);
            let size = self.span * (1. / scale);
            let _ = write!(
                radar,
                "<rect x='{}' y='{}' width='{}' height='{}' rx='1' fill='#ffffff12' stroke='#ffffff70' stroke-width='.4'/>",
                eye.0 - size.0 * 0.5,
                eye.1 - size.1 * 0.5,
                size.0,
                size.1
            );
            // Crawling, any supply will do. Mark the nearest three, the first one large.
            let mut help: Vec<_> = s.drops.iter().filter(|d| d.timer == 0).collect();
            help.retain(|_| p.down > 0);
            help.sort_by(|a, b| (a.p - p.p).len().total_cmp(&(b.p - p.p).len()));
            for d in &s.drops {
                let rank = help.iter().take(3).position(|h| std::ptr::eq(*h, d));
                let wanted =
                    matches!(d.kind, 4 | STAR_KIND | BAG_KIND) || d.kind == p.slot as usize + 4;
                if d.timer > 0 || !(if p.down > 0 { rank.is_some() } else { wanted }) {
                    continue;
                }
                let q = screen(d.p * (1. / scale), 0.);
                let _ = write!(
                    radar,
                    "<path d='M0-1.5l1.5 1.5-1.5 1.5-1.5-1.5z' transform='translate({} {}) scale({})' fill='{}'/>",
                    q.0,
                    q.1,
                    if rank == Some(0) { 2.2 } else { 1. },
                    match d.kind {
                        1 => "#7cff96",
                        4 => "#ff8040",
                        STAR_KIND => "#ffd000",
                        BAG_KIND => "#ffffff",
                        _ => "#fff3c4",
                    }
                );
            }
            for z in &s.players {
                if z.dead > 0
                    || z.id == focus
                    || z.role.is_target()
                    || z.team != p.team && s.coop.is_none() && (z.p - p.p).len() > 12.
                {
                    continue;
                }
                let q = screen(z.p * (1. / scale), 0.);
                let _ = write!(
                    radar,
                    "<path d='{}' transform='translate({} {})' fill='{}' stroke='{}' stroke-width='.5'/>",
                    // Friends are round and enemies pointed, for anyone who mixes up the colors.
                    if z.team == p.team {
                        "M-1.6 0a1.6 1.6 0 1 0 3.2 0a1.6 1.6 0 1 0-3.2 0"
                    } else {
                        "M-2.1-1.7H2.1L0 2z"
                    },
                    q.0,
                    q.1,
                    rgb(tone(z.team)),
                    if z.down > 0 { "white" } else { "#0b151c" }
                );
            }
            html("blips", &radar);
            html("objectives", &guide::stars(&s));
            radar.clear();
            // Your arrow goes last so that nothing covers it.
            let q = screen(p.p * (1. / scale), 0.);
            let f = screen(p.dir, 0.).unit();
            let _ = write!(
                radar,
                "<path d='M0-3.6L2.5 2.8 0 1.5-2.5 2.8z' fill='#d2ff34' stroke='#0b151c' stroke-width='.6' transform='translate({} {}) rotate({})'/>",
                q.0,
                q.1,
                f.0.atan2(-f.1).to_degrees()
            );
            html("heading", &radar);
        }
        let delta = (self.mouse - self.wh * 0.5) * (1. / span);
        el("reticle").set_class_name(
            if self.watching.is_some() || self.touch.on && !self.touch.aiming() {
                "watching"
            } else if p.confirm > s.tick {
                "hit"
            } else if p.dead == 0 && pointed_enemy(&s, p, self.cam, delta).is_some() {
                "foe"
            } else {
                ""
            },
        );
        // Bosses and lieutenants already have their name on the big bar.
        let billed = |a: &Player| a.role.is_boss() || matches!(a.role, Role::Elite(_));
        let mut own = V(-999., -999.);
        for a in &s.players {
            if a.dead > 0 || a.aboard {
                continue;
            }
            let q = screen(
                a.p - view,
                a.height
                    + if a.chute {
                        6.85
                    } else if a.down > 0 {
                        0.8
                    } else {
                        a.role.figure().tall
                    },
            ) * span
                + self.wh * 0.5;
            if q.0 < -80. || q.0 > w + 80. || q.1 < 0. || q.1 > h + 40. {
                continue;
            }
            for (tag, name) in self.tags.iter().zip(TAGS) {
                if tag.0 == a.id && t < tag.1 {
                    let style = el(name).style();
                    let _ =
                        style.set_property("left", &format!("{:.0}px", q.0.clamp(150., w - 150.)));
                    let _ = style.set_property("top", &format!("{:.0}px", q.1.max(190.)));
                }
            }
            // Names appear under the cursor. Bars and rescue timers are enough elsewhere.
            if a.id == focus {
                own = q;
            }
            let ally = a.team == p.team && a.id != focus;
            let name = if a.down > 0 && a.team == p.team {
                format!("✚ {}", a.down.div_ceil(HZ))
            } else if a.id == self.id && a.power > 0 {
                let (left, share, low) = shield(a.power, self.full_power);
                format!("<b class='gold{low}'>{left}<i><i style='width:{share}%'></i></i></b>")
            } else if a.id == self.id {
                "YOU".to_owned()
            } else if ally && !a.bot
                || !matches!(a.role, Role::Soldier | Role::Comrade | Role::Minion(_)) && !billed(a)
                || (q + V(0., 40.) - self.mouse).len() < 60.
            {
                a.name.clone()
            } else {
                String::new()
            };
            let color = if a.id == focus {
                0xd2ff34
            } else {
                tone(a.team)
            };
            // An arrowhead over every friend. Enemies have only their bar.
            let name = if ally {
                format!("{name}<b class=pal></b>")
            } else {
                name
            };
            self.labels
                .show(q, color, &name, Some((a.armor, a.health())));
        }
        let far = |d: &DropSite| (d.p - p.p).len();
        let nearest = s
            .drops
            .iter()
            .filter(|d| d.timer == 0 && far(d) <= 4.)
            .min_by(|a, b| far(a).total_cmp(&far(b)));
        for d in &s.drops {
            if d.timer > 0 {
                continue;
            }
            let mut q = screen(d.p - view, if d.kind == STAR_KIND { 2.3 } else { 1.15 }) * span
                + self.wh * 0.5;
            if q.0 < 0. || q.0 > w || q.1 < 0. || q.1 > h + 35. {
                continue;
            }
            if far(d) > 4. && d.kind < 4 {
                continue;
            }
            // Only one name at a time, and never across your own.
            let named = nearest.is_some_and(|n| std::ptr::eq(n, d));
            let name = if named { LOOT[d.kind] } else { "" };
            if (q.0 - own.0).abs() < 75. && (q.1 - own.1).abs() < 26. {
                q.1 = own.1 - 26.;
            }
            self.labels
                .show(q, PICK[d.kind], &format!("{}{name}", icon(d.kind)), None);
        }
        self.labels.finish();
        let _ = el("reticle").set_attribute(
            "style",
            &format!("left:{}px;top:{}px", self.mouse.0, self.mouse.1),
        );
        let mut hud = String::new();
        let mut rack = String::new();
        let over = s.coop.as_ref().filter(|c| c.phase == Phase::Won);
        if (s.pause > 0 || over.is_some()) && !el("died").class_name().is_empty() {
            el("died").set_class_name("");
        }
        if s.hill && s.pause == 0 {
            let shrink = MINUTE - s.tick % MINUTE;
            if self.watching.is_none() && s.outside(p.p) && p.dead == 0 {
                hud.push_str("<div class='zone danger'>GET BACK IN THE ZONE</div>");
            } else if s.left > MINUTE && shrink <= 15 * HZ {
                let _ = write!(
                    hud,
                    "<div class=zone>Zone shrinks in {}</div>",
                    shrink.div_ceil(HZ)
                );
            }
        }
        if let Some(c) = &s.coop {
            let here = stage(s.level);
            let foes = s.players.iter().filter(|a| a.bot && a.dead == 0);
            let left = foes.clone().count() + c.queued as usize;
            let (title, rest) = match c.phase {
                Phase::Gather => ("Camp".to_owned(), c.code.clone()),
                Phase::Wave => {
                    let (n, of) = (c.wave + 1 - here.first, WAVES + 1 - here.first);
                    (format!("Wave {n}/{of}"), format!("{left} left"))
                }
                Phase::Objective => {
                    let n = foes.clone().filter(|a| a.role.is_target()).count();
                    let rest = match here.goal {
                        Goal::Hold(_) => format!("{}%", c.goal),
                        _ => format!("{n} left"),
                    };
                    (here.target.name.to_owned(), rest)
                }
                Phase::Boss => ("Boss".to_owned(), s.level.name().to_owned()),
                Phase::Moving => ("Next".to_owned(), "End of the line".to_owned()),
                Phase::Won => ("Victory".to_owned(), s.level.name().to_owned()),
            };
            let _ = write!(
                hud,
                "<div class='score coop' data-standings><div>{title}</div><div class=time>{rest}</div></div>"
            );
            // Several bosses share one bar, and the fallen still count as empty.
            let bosses: Vec<_> = foes.clone().filter(|a| a.role.is_boss()).collect();
            let elite = foes.clone().find(|a| matches!(a.role, Role::Elite(_)));
            let bar = if let Some(b) = bosses.first() {
                let hp: i32 = bosses.iter().map(|b| b.hp).sum();
                let all = b.full() * here.bosses.len().max(bosses.len()) as i32;
                Some((here.boss.name, hp * 100 / all.max(1)))
            } else {
                elite.map(|e| (e.name.as_str(), e.health()))
            };
            if let Some((name, health)) = bar {
                let struck = bosses.iter().any(|b| b.weak > 0 && s.tick < b.weak + 9);
                let weak = here.weakness.0 as usize;
                let hint = if bosses.is_empty() {
                    String::new()
                } else {
                    format!(
                        "<span>{} Weak to: {}</span>",
                        icon(loot(weak)),
                        WEAPONS[weak - 2]
                    )
                };
                let _ = write!(
                    hud,
                    "<div class='boss{}'><b>{name}</b><div class=bar><i style='width:{health}%'></i></div>{hint}</div>",
                    if struck { " struck" } else { "" },
                );
            }
        } else if s.hill {
            let _ = write!(
                hud,
                "<div class=score data-standings><div>{}<small>left</small></div><div class=time>{}</div><div>{}<small>kills</small></div></div>",
                s.alive(),
                clock(s.left),
                // Yours, even while you follow someone else.
                s.players
                    .iter()
                    .find(|a| a.id == self.id)
                    .map_or(0, |a| a.kills)
            );
        } else {
            let _ = write!(
                hud,
                "<div class=score data-standings><div style='color:{}'>{}</div><div class=time>{}</div><div style='color:{}'>{}</div></div>",
                rgb(tone(p.team)),
                s.scores[p.team].kills,
                clock(s.left),
                rgb(tone(1 - p.team)),
                s.scores[1 - p.team].kills
            );
        }
        if self.watching.is_none() && p.dead == 0 && p.streak >= 2 && s.coop.is_none() {
            let _ = write!(hud, "<div class=streak>{} in a row</div>", p.streak);
        }
        hud.push_str("<div class=feed>");
        for (tick, line) in s.feed.iter().take(3) {
            if s.tick.saturating_sub(*tick) < 120 {
                let _ = write!(hud, "<span>{}</span><br>", tinted(line, &s, focus));
            }
        }
        if self.watching.is_some() {
            hud.push_str("</div>");
            if !self.keys.contains("Tab") {
                let _ = write!(
                    hud,
                    "<div class='spectator'><div data-follow=-1><kbd>←</kbd> </div><div class='followed'><small>Watching{} · {} HP</small><b>{}</b></div><div data-follow=1><kbd>→</kbd></div></div>",
                    if p.bot { " bot" } else { "" },
                    p.hp,
                    p.name
                );
            }
        } else {
            // Show each gauge only while it matters.
            let _ = write!(
                hud,
                "</div><div class=life><div class=vitals><span class=hp>{}{}</span>",
                icon(1),
                p.hp
            );
            if p.armor > 0 {
                let _ = write!(hud, "<span class=armor>{}{}</span>", icon(0), p.armor);
            }
            let _ = write!(
                hud,
                "</div><div class='bar hp'><i style='width:{}%'></i></div>",
                p.hp
            );
            if p.medkits > 0 {
                let _ = write!(
                    hud,
                    "<div class=kits>{} {} medkit{}</div>",
                    icon(1),
                    p.medkits,
                    if p.medkits == 1 { "" } else { "s" }
                );
            }
            let stamina = (p.stamina * 100) / STAMINA;
            if stamina < 100 {
                let _ = write!(
                    hud,
                    "<div class=gauge>Sprint<div class=bar><i style='width:{stamina}%'></i></div></div>"
                );
            }
            if p.flying || p.fuel < 10 * HZ {
                let _ = write!(
                    hud,
                    "<div class='gauge jet'>Jet {}<div class=bar><i style='width:{}%'></i></div></div>",
                    clock(p.fuel),
                    p.fuel * 100 / FUEL
                );
            }
            hud.push_str("</div>");
            let k = self.slot as usize;
            let _ = write!(hud, "<div class=ammo><small>{}</small>", WEAPONS[k - 2]);
            if p.load > 0 && p.slot == self.slot {
                hud.push_str(if self.slot == FLAMER {
                    "<b class=wait>Refueling</b>"
                } else {
                    "<b class=wait>Reloading</b>"
                });
            } else if p.ammo[k] == 0 && p.reserve[k] == 0 {
                hud.push_str(if self.slot == FLAMER {
                    "<b class=wait>No fuel</b>"
                } else {
                    "<b class=wait>No ammo</b>"
                });
            } else if self.slot == CHAINSAW {
                hud.push_str("<b>∞</b>");
            } else if self.slot == FLAMER {
                let _ = write!(
                    hud,
                    "<b class='tank{}'><i style='width:{}%'></i></b>",
                    if p.ammo[k] * 4 <= MAGS[k] { " low" } else { "" },
                    p.ammo[k] as u32 * 100 / MAGS[k] as u32
                );
            } else {
                let _ = write!(hud, "<b>{}</b>", p.ammo[k]);
            }
            hud.push_str("</div>");
            for (key, i) in RACK.iter().map(|&k| k as usize).enumerate() {
                let (packs, kind) = match i {
                    6 => (p.ammo[6].to_string(), 4),
                    8 => ("∞".to_owned(), 12),
                    // Fuel is counted by the tank, with the open one as a share.
                    7 => (
                        format!(
                            "{}%",
                            p.ammo[7] as u32 * 100 / MAGS[7] as u32 + p.reserve[7] as u32 * 100
                        ),
                        i + 4,
                    ),
                    // All that is left, loaded or not.
                    _ => (
                        (p.ammo[i] as u32 + p.reserve[i] as u32 * MAGS[i] as u32).to_string(),
                        i + 4,
                    ),
                };
                let _ = write!(
                    rack,
                    "<div class='{}{}' data-slot={i} title='{}'><b>{}</b>{}<span>{packs}</span></div>",
                    if i == k { "active" } else { "" },
                    if p.reserve[i] == 0 && p.ammo[i] == 0 {
                        " empty"
                    } else {
                        ""
                    },
                    WEAPONS[i - 2],
                    key + 1,
                    icon(kind)
                );
            }
            let msg = if !self.online {
                "Connection lost. Reconnecting".into()
            } else if s.pause > 0 || over.is_some() {
                // The panel in the middle says what comes next.
                String::new()
            } else if p.aboard {
                format!(
                    "{} to jump · {}",
                    if self.touch.on { "Tap JUMP" } else { "Space" },
                    FLIGHT.saturating_sub(s.tick).div_ceil(HZ)
                )
            } else if p.chute {
                if self.touch.on {
                    "Left thumb to steer"
                } else {
                    "WASD to steer"
                }
                .into()
            } else if s.hill && p.dead > 0 {
                "You are in next round".into()
            } else if p.dead > 0 {
                format!(
                    "{} in {}",
                    if s.coop.is_some() {
                        "Back up"
                    } else {
                        "Respawn"
                    },
                    p.dead.div_ceil(HZ)
                )
            } else if p.down > 0 {
                format!("Get a kill or crawl to any supply · {}", clock(p.down))
            } else if p.rescue > 0 {
                format!("Reviving {}%", p.rescue * 100 / 60)
            } else if s
                .players
                .iter()
                .any(|b| b.team == p.team && b.down > 0 && (p.p - b.p).len() < 2.7)
            {
                "Stay close to revive".into()
            } else if !p.haul.is_empty() {
                format!("Looted {}", p.haul)
            } else if let Some(d) = s.drops.iter().find(|d| d.kind == STAR_KIND) {
                format!(
                    "Grab your star to become invincible · {}",
                    d.until.saturating_sub(s.tick).div_ceil(HZ)
                )
            } else if p.rapid + p.speed > 0 {
                format!(
                    "{}{} {}",
                    if p.rapid > 0 { "Rapid fire " } else { "" },
                    if p.speed > 0 { "Overdrive" } else { "" },
                    p.rapid.max(p.speed).div_ceil(HZ)
                )
            } else if let Some(c) = &s.coop {
                match c.phase {
                    Phase::Objective => stage(s.level).hint.into(),
                    Phase::Boss if s.tick < c.until + 12 * HZ => stage(s.level).tip.into(),
                    _ => String::new(),
                }
            } else {
                String::new()
            };
            if !msg.is_empty() {
                let _ = write!(hud, "<div class=message>{msg}</div>");
            }
            // On its own, so that no other message can hide it.
            if p.power > 0 && p.dead == 0 && s.pause == 0 && over.is_none() {
                let (left, share, low) = shield(p.power, self.full_power);
                let _ = write!(
                    hud,
                    "<div class='proof{low}'>Invincible <b>{left}</b><div class=bar><i style='width:{share}%'></i></div></div>"
                );
            }
        }
        if s.pause > 0 || over.is_some() && self.page.is_none() || self.keys.contains("Tab") {
            let title = if let Some(c) = over {
                let wait = c.until.saturating_sub(s.tick).div_ceil(HZ);
                let gain = match (&self.debrief, p.run.latest) {
                    (None, 1..) => format!(
                        "<i class=gain>+{} points · {} so far</i>",
                        record::grouped(p.run.latest),
                        record::grouped(p.run.points)
                    ),
                    _ => String::new(),
                };
                format!(
                    "{} IS FREE<i>{}</i>{gain}<i>Camp in {wait}s</i>",
                    s.level.name(),
                    stage(s.level).won
                )
            } else if s.pause > 0 {
                format!(
                    "{} · {} IN {}s",
                    if s.hill {
                        s.victor()
                            .map_or("DRAW".to_owned(), |a| format!("{} WINS", a.name))
                    } else {
                        s.winner()
                            .map_or("DRAW", |j| if j == p.team { "VICTORY" } else { "DEFEAT" })
                            .to_owned()
                    },
                    s.level.next().name(),
                    s.pause.div_ceil(HZ)
                )
            } else {
                s.level.name().to_owned()
            };
            let _ = write!(
                hud,
                "<div class=leader><b>{title}</b>{}<small>♫ {}</small><div class=teams style='display:flex'>",
                self.debrief.as_deref().unwrap_or_default(),
                TRACKS[if self.triumph { VICTORY } else { s.track } % TRACKS.len()]
            );
            if s.hill {
                for (column, chunk) in s.standings().chunks(25).enumerate() {
                    hud.push_str("<table><tr><th>#</th><th>SOLO</th><th>K</th><th title=Deaths>D</th><th>TIME</th></tr>");
                    for (i, a) in chunk.iter().enumerate() {
                        let _ = write!(
                            hud,
                            "<tr{} style='color:{}'><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                            if a.id == self.id { " class=me" } else { "" },
                            if a.id == self.id {
                                "#d2ff34"
                            } else if a.dead > 0 {
                                "#9aabba"
                            } else {
                                "white"
                            },
                            column * 25 + i + 1,
                            a.name,
                            a.kills,
                            a.deaths,
                            if a.dead == 0 {
                                "ALIVE".into()
                            } else {
                                clock(a.eliminated)
                            }
                        );
                    }
                    hud.push_str("</table>");
                }
            } else {
                for j in [p.team, 1 - p.team]
                    .into_iter()
                    .take(if s.coop.is_some() { 1 } else { 2 })
                {
                    let mut list: Vec<_> = s.players.iter().filter(|a| a.team == j).collect();
                    list.sort_by_key(|a| std::cmp::Reverse((a.kills, a.saves)));
                    let _ = write!(
                        hud,
                        "<table style='color:{}'><tr><th>{} ({})</th><th>K</th><th title=Deaths>D</th><th>REV</th>{}</tr>",
                        rgb(tone(j)),
                        if s.coop.is_some() {
                            "Independent Patriots"
                        } else {
                            ["Your team", "Enemy team"][usize::from(j != p.team)]
                        },
                        list.len(),
                        if s.coop.is_some() {
                            "<th>POINTS</th>"
                        } else {
                            ""
                        }
                    );
                    for a in list {
                        let points = if s.coop.is_some() {
                            format!("<td>{}</td>", record::grouped(a.run.points))
                        } else {
                            String::new()
                        };
                        let _ = write!(
                            hud,
                            "<tr{}><td>{}{}</td><td>{}</td><td>{}</td><td>{}</td>{points}</tr>",
                            if a.id == self.id { " class=me" } else { "" },
                            if a.bot { "" } else { "● " },
                            a.name,
                            a.kills,
                            a.deaths,
                            a.saves
                        );
                    }
                    hud.push_str("</table>");
                }
            }
            hud.push_str("</div></div>");
        }
        if self.last_rack != rack {
            html("rack", &rack);
            self.last_rack = rack;
        }
        if self.last_hud != hud {
            html("hud", &hud);
            self.last_hud = hud;
        }
    }
    fn send(&mut self, ws: &WebSocket) {
        if self.id == 0 || !self.online {
            return;
        }
        // A lost Wi-Fi link may leave the browser socket open without frames.
        if self.ticket.is_some() && now() - self.received > 15. {
            let _ = ws.close();
            return;
        }
        let special = self.take_cast();
        let key = |k: &str| self.keys.contains(k) as i32 as f32;
        let u = key("KeyD") - key("KeyA");
        let v = key("KeyS") - key("KeyW");
        let delta = (self.mouse - self.wh * 0.5) * (self.span.0 / self.wh.0);
        let mut aim =
            self.cam + unproject(delta + V(0., if matches!(self.slot, 4..=6) { 0. } else { 0.86 }));
        if let Some(me) = self.s.players.iter().find(|p| p.id == self.id) {
            if self.touch.on {
                aim = self.touch.target(&self.s, &self.walls, me, self.slot);
            } else if let Some(enemy) = pointed_enemy(&self.s, me, self.cam, delta) {
                aim = enemy.p;
            }
        }
        let touch = &self.touch;
        let input = Input {
            aim,
            mv: unproject(V(u, v) + touch.stride()),
            special,
            fire: (self.fire || self.click || touch.firing(self.slot, now())) && !self.manual,
            slot: self.slot,
            thrust: self.keys.contains("Space") || touch.jet,
            sprint: key("ShiftLeft") + key("ShiftRight") > 0. || touch.sprinting(),
        };
        self.touch.sent();
        let _ = ws.send_with_str(&serde_json::to_string(&input).unwrap());
        self.click = false;
    }
}
#[test]
fn a_cast_waits_for_send_but_cannot_cross_a_menu_or_round_end() {
    let mut a = Client {
        id: 1,
        online: true,
        ..Default::default()
    };
    a.s.players.push(Player {
        id: 1,
        hero: 1,
        ..Default::default()
    });
    a.request_cast();
    a.keys.remove("KeyQ");
    assert!(a.take_cast());
    assert!(!a.take_cast());
    a.request_cast();
    a.manual = true;
    assert!(!a.take_cast());
    assert!(!a.can_cast());
    a.manual = false;
    a.s.pause = 1;
    a.request_cast();
    assert!(!a.special);
    a.s.pause = 0;
    a.s.coop = Some(Coop::default());
    assert!(!a.can_cast());
    a.s.coop.as_mut().unwrap().phase = Phase::Won;
    assert!(!a.can_cast());
    a.s.coop = None;
    a.s.players[0].dead = 1;
    assert!(!a.can_cast());
    a.s.players[0].dead = 0;
    a.watching = Some(2);
    assert!(!a.can_cast());
}
/// Why the page had to start over, for the next page to say.
const FAREWELL: &str = "denver-rumble.farewell";
const CALLSIGN: &str = "denver-rumble.callsign";
fn field(id: &str) -> HtmlInputElement {
    el(id).unchecked_into()
}
const HERO: &str = "denver-rumble.hero";
/// The champions to pick from, and what there is to say about this one.
fn lineup(picked: u8) {
    html("heroes", &cards(picked));
    let n = (picked as usize).clamp(1, HEROES.len()) - 1;
    html("champion", HEROES[n]);
    html("tag", pick::TAGS[n]);
    html("moveName", MOVES[n].name);
    html("moveHint", MOVES[n].hint);
}
fn cards(picked: u8) -> String {
    let mut out = String::new();
    for (i, name) in HEROES.iter().enumerate() {
        let n = i + 1;
        let on = n == picked as usize;
        let _ = write!(
            out,
            "<button type=button data-hero={n} aria-pressed={on} title='{name}' style='--n:{i}'><i></i>{name}</button>"
        );
    }
    out
}
/// Leave the title screen: remember the callsign, wake the sound and ask to join.
fn enter(a: &Rc<RefCell<Client>>, ws: &WebSocket, prefix: &str) {
    let name = field("name").value();
    ready(false);
    if let Ok(Some(s)) = win().local_storage() {
        let _ = s.set_item(CALLSIGN, name.trim());
    }
    for id in ["name", "code"] {
        let _ = el(id).blur();
    }
    if a.borrow().touch.on {
        fill_screen();
    }
    // Keep one audio context when retrying after a full match.
    {
        let mut guard = a.borrow_mut();
        let c = &mut *guard;
        // Whoever is very quick gets here before the sound is ready.
        while c.bank.is_none() && (!c.deaf || c.audio.is_some()) {
            let had = c.audio.is_some();
            c.tune_up();
            if had {
                break;
            }
        }
        if let (None, Some(ctx), Some(master)) = (&c.music, &c.audio, &c.master) {
            c.music = music::Deck::new(ctx, master).ok();
            c.announcer = Some(voice::Announcer::new(ctx, master));
            c.cast = Some(voice::Cast::new(master));
        }
    }
    // Phones start and return with the sound asleep.
    if let Some(ctx) = &a.borrow().audio {
        attempt(ctx, "resume", &JsValue::UNDEFINED);
    }
    let hero = a.borrow().hero;
    if hero == LION {
        a.borrow_mut().slot = CHAINSAW;
    }
    let _ = ws.send_with_str(&format!("hero:{hero}"));
    let _ = ws.send_with_str(&format!("{prefix}{name}"));
}
#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    el("version").set_text_content(Some(concat!("v", env!("CARGO_PKG_VERSION"))));
    std::panic::set_hook(Box::new(|msg| {
        console::error_1(&msg.to_string().into());
        // The page explains it and offers a reload.
        let say = js_sys::Reflect::get(&win(), &"crashed".into())
            .and_then(|f| f.dyn_into::<js_sys::Function>());
        let _ = say.and_then(|f| f.call0(&JsValue::NULL));
    }));
    let canvas = el("field").dyn_into::<HtmlCanvasElement>()?;
    let mut render = Render::new(&canvas);
    let loc = win().location();
    let url = format!(
        "{}://{}/ws",
        if loc.protocol()? == "https:" {
            "wss"
        } else {
            "ws"
        },
        loc.host()?
    );
    let socket = WebSocket::new(&url)?;
    socket.set_binary_type(BinaryType::Arraybuffer);
    let socket = Rc::new(RefCell::new(socket));
    let a = Rc::new(RefCell::new(Client {
        jokes: voice::Jokes::deaths(),
        quips: voice::Jokes::quips(),
        zoom: 1.,
        wheeled: (0., 0.),
        swapped: 0.,
        leaned: (0., 0.),
        auto: (1., 0.),
        hero: 1,
        slot: 2,
        ..Default::default()
    }));
    let b = a.clone();
    let ws = socket.clone();
    socket.borrow().set_onopen(Some(&handler(move |_| {
        let mut c = b.borrow_mut();
        if let Some(ticket) = &c.ticket {
            // Stay offline until the campaign acknowledges us. The title stream
            // can contain an arena player with exactly our old ID.
            let _ = ws.borrow().send_with_str(&format!("resume:{ticket}"));
            return;
        }
        if c.dropped {
            // A fresh page also brings the current version of the game.
            c.leaving = true;
            let _ = win().location().reload();
            return;
        }
        c.online = true;
        html("net", "");
        ready(true);
        if page().hidden() {
            let _ = ws.borrow().send_with_str("hide");
        }
    })));
    // The server sends nothing to a title screen that nobody can see.
    let ws = socket.clone();
    bind(&page(), "visibilitychange", move |_| {
        let _ = ws
            .borrow()
            .send_with_str(if page().hidden() { "hide" } else { "show" });
    });
    let b = a.clone();
    let ws = socket.clone();
    socket.borrow().set_onclose(Some(&handler(move |_| {
        let mut c = b.borrow_mut();
        if c.leaving {
            return;
        }
        let was_in = std::mem::take(&mut c.online);
        c.dropped |= was_in;
        html(
            "net",
            if was_in {
                "Connection lost. Reconnecting"
            } else {
                "Could not connect. The server may be full. Trying again"
            },
        );
        ready(false);
        redial(ws.clone());
    })));
    let b = a.clone();
    let ws = socket.clone();
    let mut wire = wire::Reader::default();
    socket.borrow().set_onmessage(Some(&handler(move |e| {
        let data = e.unchecked_into::<MessageEvent>().data();
        if let Some(text) = data.as_string() {
            if text == "pending" {
                // The server is still waiting for the old socket to time out.
                let _ = ws.borrow().close();
                return;
            }
            b.borrow_mut().receive(text);
        } else if data.is_instance_of::<js_sys::ArrayBuffer>() {
            let frame = js_sys::Uint8Array::new(&data).to_vec();
            let Some(json) = wire.read(&frame) else {
                return;
            };
            if !b.borrow().online {
                return;
            }
            match serde_json::from_slice(&json) {
                Ok(next) => {
                    let mut c = b.borrow_mut();
                    if c.accepts(&next) {
                        c.apply_snapshot(next);
                    }
                }
                Err(_) => outdated(),
            }
        }
    })));
    let b = a.clone();
    let storage = win().local_storage().ok().flatten();
    if let Some(saved) = storage.as_ref().and_then(|s| {
        let get = |key| s.get_item(key).ok().flatten();
        // The game used to be called Iron Relay.
        get(CALLSIGN).or_else(|| get("iron-relay.callsign"))
    }) {
        el("name")
            .unchecked_into::<HtmlInputElement>()
            .set_value(&saved);
    }
    let saved = storage
        .as_ref()
        .and_then(|s| s.get_item(HERO).ok().flatten())
        .and_then(|n| n.parse().ok())
        .filter(|n| (1..=HEROES.len() as u8).contains(n));
    a.borrow_mut().hero = saved.unwrap_or(1);
    a.borrow_mut().runs = record::read(
        storage
            .as_ref()
            .and_then(|s| s.get_item(record::KEY).ok().flatten()),
    );
    lineup(a.borrow().hero);
    let c = a.clone();
    bind(&el("heroes"), "click", move |e| {
        let n = within(&e, "[data-hero]").and_then(|t| t.get_attribute("data-hero"));
        if let Some(n) = n.and_then(|n| n.parse().ok()) {
            c.borrow_mut().choose_hero(n);
        }
    });
    let c = a.clone();
    let ws = socket.clone();
    bind(&el("again"), "pointerdown", move |e| {
        let n = within(&e, "[data-hero]").and_then(|t| t.get_attribute("data-hero"));
        if let Some(n) = n.and_then(|n| n.parse().ok()) {
            c.borrow_mut().choose_hero(n);
            let _ = ws.borrow().send_with_str(&format!("hero:{n}"));
        }
    });
    // First the kind of game, then the champion.
    for (id, hill) in [("versus", false), ("king", true)] {
        let b = a.clone();
        bind(&el(id), "click", move |_| {
            let mut c = b.borrow_mut();
            if c.s.humans() == 0 {
                c.hill = hill;
            }
            c.pick_for(pick::Goal::Arena);
        });
    }
    bind(&el("deploy"), "click", |_| {
        html("squadNote", "");
        el("squad").set_hidden(false);
    });
    if let Ok(Some(s)) = win().session_storage()
        && let Ok(Some(why)) = s.get_item(FAREWELL)
    {
        let _ = s.remove_item(FAREWELL);
        html("squadNote", &why);
        el("squad").set_hidden(false);
    }
    // Friends arrive on a link that ends in the code.
    let invited = loc.hash().unwrap_or_default();
    let invited = invited.trim_start_matches('#').to_owned();
    if !invited.is_empty() {
        field("code").set_value(&invited);
        el("squad").set_hidden(false);
    }
    let c = a.clone();
    bind(&el("found"), "click", move |_| {
        c.borrow_mut().pick_for(pick::Goal::Coop(String::new()));
    });
    let c = a.clone();
    bind(&el("byCode"), "submit", move |e| {
        e.prevent_default();
        let code = field("code").value().trim().replace(':', "");
        // An empty code would open a new campaign.
        if code.is_empty() {
            html("squadNote", "Type the code your friend sees");
        } else {
            c.borrow_mut().pick_for(pick::Goal::Coop(code));
        }
    });
    let c = a.clone();
    bind(&el("open"), "click", move |e| {
        if let Some(code) = within(&e, "[data-code]").and_then(|t| t.get_attribute("data-code")) {
            c.borrow_mut().pick_for(pick::Goal::Coop(code));
        }
    });
    // The champion is picked: off to the game.
    let ws = socket.clone();
    bind(&el("who"), "submit", move |e| {
        e.prevent_default();
        // Enter in the callsign field gets here even while the button is off.
        if el("go").has_attribute("disabled") {
            return;
        }
        let prefix = {
            let c = b.borrow();
            let mode = if c.hill { "hill:" } else { "" };
            let choice = c
                .preview
                .and_then(|l| Level::ALL.iter().position(|&x| x == l));
            match (&c.pick.goal, choice) {
                (pick::Goal::Coop(code), _) => format!("coop:{code}:"),
                (_, Some(n)) => format!("join:{mode}{n}:"),
                (_, None) => format!("join:{mode}"),
            }
        };
        enter(&b, &ws.borrow(), &prefix);
    });
    let c = a.clone();
    bind(&el("back"), "click", move |_| {
        let mut c = c.borrow_mut();
        c.leave_pick();
        el("squad").set_hidden(c.pick.goal == pick::Goal::Arena);
    });
    for (id, by) in [("before", -1), ("after", 1)] {
        let c = a.clone();
        bind(&el(id), "click", move |_| c.borrow_mut().next_hero(by));
    }
    // Drag to turn the figure round, and the wheel for a closer look.
    let c = a.clone();
    bind(&el("pick"), "pointerdown", move |e| {
        let e = e.unchecked_into::<PointerEvent>();
        if within(&e, "button,input,label").is_none() && e.button() == 0 {
            let _ = field("name").blur();
            c.borrow_mut()
                .pick
                .press(e.pointer_id(), e.client_x() as f32);
        }
    });
    let c = a.clone();
    bind(&el("pick"), "wheel", move |e| {
        e.prevent_default();
        c.borrow_mut()
            .pick
            .wheel(notch(&e.unchecked_into::<WheelEvent>()));
    });
    let c = a.clone();
    let ws = socket.clone();
    bind(&el("camp"), "click", move |e| {
        if let Some(b) = within(&e, "[data-copy]") {
            let link = c.borrow().link.clone();
            copy(&b, link);
            return;
        }
        if within(&e, "#begin").is_some() {
            let _ = ws.borrow().send_with_str("start");
        } else if let Some(n) =
            within(&e, "[data-stage]").and_then(|t| t.get_attribute("data-stage"))
        {
            let _ = ws.borrow().send_with_str(&format!("stage:{n}"));
        }
    });
    // The map between stages. Its buttons are not a place to drag from.
    let b = a.clone();
    bind(&el("route"), "pointerdown", move |e| {
        let e = e.unchecked_into::<PointerEvent>();
        let mut a = b.borrow_mut();
        a.fingers(e.pointer_type() == "touch");
        if within(&e, "[data-zoom]").is_none() && e.button() == 0 {
            let at = V(e.client_x() as f32, e.client_y() as f32);
            a.atlas.press(e.pointer_id(), at);
        }
    });
    let b = a.clone();
    bind(&el("route"), "click", move |e| {
        let k = within(&e, "[data-zoom]").and_then(|t| t.get_attribute("data-zoom"));
        if let Some(k) = k.and_then(|k| k.parse().ok()) {
            b.borrow_mut().atlas.button(k, now());
        }
    });
    let b = a.clone();
    bind(&el("route"), "wheel", move |e| {
        // Pinching a trackpad would zoom the whole page.
        e.prevent_default();
        let e = e.unchecked_into::<WheelEvent>();
        let at = V(e.client_x() as f32, e.client_y() as f32);
        let by = notch(&e) * if e.ctrl_key() { 5. } else { 1. };
        b.borrow_mut().atlas.wheel(at, by);
    });
    let b = a.clone();
    bind(&el("choose"), "click", move |_| {
        let mut c = b.borrow_mut();
        if c.s.humans() == 0 {
            c.preview = Some(c.preview.unwrap_or(c.s.level).next());
        }
    });
    for (id, shown) in [("thanks", true), ("enough", false)] {
        bind(&el(id), "click", move |_| el("credits").set_hidden(!shown));
    }
    let b = a.clone();
    bind(&el("paper"), "click", move |e| {
        if within(&e, "#skip").is_some() {
            b.borrow_mut().skipped = true;
        }
    });
    bind(&el("alone"), "click", |_| el("squad").set_hidden(true));
    for (id, v) in [("guide", true), ("close", false)] {
        let b = a.clone();
        bind(&el(id), "click", move |_| b.borrow_mut().manual(v));
    }
    let b = a.clone();
    bind(&win(), "wheel", move |e| {
        let e = e.unchecked_into::<WheelEvent>();
        let mut c = b.borrow_mut();
        if c.id != 0 && !c.manual && c.stop.is_none() && !e.ctrl_key() {
            if e.shift_key() {
                // Some systems turn the wheel sideways while Shift is down.
                let by = if e.delta_y() == 0. {
                    e.delta_x()
                } else {
                    e.delta_y()
                } as f32;
                let pixels = if e.delta_mode() == 0 { 1. } else { 33. };
                c.zoom_by((-(by * pixels).clamp(-120., 120.) * 0.0012).exp());
            } else {
                c.scroll(notch(&e));
            }
        }
    });
    for (id, pressed) in [("keydown", true), ("keyup", false)] {
        let b = a.clone();
        let ws = socket.clone();
        bind(&win(), id, move |e| {
            let e = e.unchecked_into::<KeyboardEvent>();
            let mut a = b.borrow_mut();
            if pressed
                && let Some(ctx) = &a.audio
                && ctx.state() != AudioContextState::Running
            {
                attempt(ctx, "resume", &JsValue::UNDEFINED);
            }
            let code = e.code();
            if code == "Escape" && pressed && !e.repeat() {
                for id in ["credits", "squad"] {
                    if !el(id).hidden() {
                        el(id).set_hidden(true);
                        return;
                    }
                }
                if a.pick.open {
                    a.leave_pick();
                    el("squad").set_hidden(a.pick.goal == pick::Goal::Arena);
                    return;
                }
                let v = !a.manual;
                a.manual(v);
                return;
            }
            if a.pick.open && pressed && within(&e, "input").is_none() {
                match code.as_str() {
                    "ArrowLeft" | "ArrowUp" => a.next_hero(-1),
                    "ArrowRight" | "ArrowDown" => a.next_hero(1),
                    _ => {}
                }
            }
            if a.id == 0 || a.manual {
                return;
            }
            if a.watching.is_some() && matches!(code.as_str(), "ArrowLeft" | "ArrowRight") {
                e.prevent_default();
                if pressed && !e.repeat() {
                    let id = follow(
                        &a.s,
                        a.id,
                        a.watching,
                        if code == "ArrowLeft" { -1 } else { 1 },
                    );
                    a.watch(id);
                }
                return;
            }
            if a.page.is_some() && pressed && code == "Enter" {
                a.skipped = true;
            }
            if code == "Tab" {
                e.prevent_default()
            }
            let camped = |c: &Coop| c.phase == Phase::Gather;
            if code == "Enter" && pressed && a.s.coop.as_ref().is_some_and(camped) {
                e.prevent_default();
                let _ = ws.borrow().send_with_str("start");
            }
            if pressed {
                if code == "Space" {
                    e.prevent_default();
                }
                match code.as_str() {
                    "Equal" | "NumpadAdd" if a.stop.is_some() => a.atlas.button(1.25, now()),
                    "Minus" | "NumpadSubtract" if a.stop.is_some() => a.atlas.button(0.8, now()),
                    _ => {}
                }
                if code == "KeyQ" && !e.repeat() {
                    a.request_cast();
                }
                if code == "KeyB" && !e.repeat() {
                    a.quiet = !a.quiet;
                }
                if code == "KeyV" && !e.repeat() {
                    a.no_shake = !a.no_shake;
                }
                if code == "KeyM" && !e.repeat() {
                    a.muted = !a.muted
                }
                if let Some(k) = code
                    .strip_prefix("Digit")
                    .and_then(|s| s.parse::<u8>().ok())
                {
                    // The dead have no use for weapons, so the numbers pick a champion.
                    let dead = a.s.players.iter().any(|p| p.id == a.id && p.dead > 0);
                    if dead && a.mortal() && (1..=HEROES.len()).contains(&(k as usize)) {
                        a.choose_hero(k);
                        let _ = ws.borrow().send_with_str(&format!("hero:{k}"));
                        return;
                    }
                    if let Some(&slot) = RACK.get((k as usize).wrapping_sub(1)) {
                        a.slot = slot;
                    }
                }
                a.keys.insert(code);
            } else {
                a.keys.remove(&code);
            }
        });
    }
    let b = a.clone();
    bind(&win(), "blur", move |_| {
        let mut a = b.borrow_mut();
        a.keys.clear();
        a.fire = false;
        a.click = false;
        a.special = false;
        a.touch.release();
    });
    if win()
        .match_media("(hover: none) and (pointer: coarse)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches())
    {
        a.borrow_mut().fingers(true);
    }
    a.borrow_mut().no_blur = win()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches());
    bind(&el("speech"), "animationend", |_| html("speech", ""));
    // Runs before the page reacts to the same press.
    for id in [
        "pad", "hud", "rack", "special", "jet", "menu", "closer", "wider", "home", "manual",
        "credits", "squad", "camp",
    ] {
        let b = a.clone();
        bind(&el(id), "pointerdown", move |e| {
            let e = e.unchecked_into::<PointerEvent>();
            let mut a = b.borrow_mut();
            a.fingers(e.pointer_type() == "touch");
            if let Some(ctx) = &a.audio {
                if ctx.state() != AudioContextState::Running {
                    attempt(ctx, "resume", &JsValue::UNDEFINED);
                }
            }
            if !a.touch.on {
                return;
            }
            match id {
                "jet" if a.id != 0 && !a.manual => a.touch.jet = !a.touch.jet,
                "closer" => a.zoom_by(1.2),
                "wider" => a.zoom_by(1. / 1.2),
                "pad" | "hud" | "rack" => a.press(&e),
                "special" => a.request_cast(),
                _ => {}
            }
        });
    }
    // Otherwise a long press selects text, and a double tap zooms the page.
    for id in ["pad", "hud", "rack", "special", "jet", "closer", "wider"] {
        bind(&el(id), "touchstart", |e| e.prevent_default());
    }
    let b = a.clone();
    bind(&el("menu"), "click", move |_| b.borrow_mut().manual(true));
    // Closing the connection leaves the match. A fresh page is the title screen.
    let b = a.clone();
    let ws = socket.clone();
    bind(&el("leave"), "click", move |_| {
        b.borrow_mut().leaving = true;
        let _ = ws.borrow().send_with_str("leave");
        let _ = win().location().set_hash("");
        let _ = win().location().reload();
    });
    for id in ["setMusic", "setSound", "setShake", "setBlur"] {
        let b = a.clone();
        bind(&el(id), "click", move |_| {
            let mut a = b.borrow_mut();
            match id {
                "setMusic" => a.quiet = !a.quiet,
                "setSound" => a.muted = !a.muted,
                "setBlur" => a.no_blur = !a.no_blur,
                _ => a.no_shake = !a.no_shake,
            }
            a.settings();
        });
    }
    for k in ["pointermove", "pointerup", "pointercancel"] {
        let b = a.clone();
        let ws = socket.clone();
        bind(&win(), k, move |e| {
            let e = e.unchecked_into::<PointerEvent>();
            let mut a = b.borrow_mut();
            let finger = e.pointer_id();
            if a.pick.open {
                let at = V(e.client_x() as f32, e.client_y() as f32);
                let wh = a.wh;
                if k == "pointermove" {
                    a.pick.point(finger, at, wh, now());
                } else {
                    a.pick.release(finger);
                }
            }
            if a.stop.is_some() {
                let at = V(e.client_x() as f32, e.client_y() as f32);
                let (touch, me, t) = (a.touch.on, a.id, now());
                let host = a.s.coop.as_ref().is_some_and(|c| c.host == me);
                match k {
                    "pointermove" => {
                        if !a.atlas.drag(finger, at) && !touch {
                            a.atlas.hover(within(&e, "#route").map(|_| at));
                        }
                    }
                    "pointerup" => {
                        if let Some(n) = a.atlas.lift(finger, touch, host, t) {
                            let _ = ws.borrow().send_with_str(&format!("stage:{n}"));
                        }
                    }
                    _ => a.atlas.cancel(finger),
                }
            }
            if k == "pointermove" {
                let travel = a.travel();
                let to = V(e.client_x() as f32, e.client_y() as f32);
                let k = a.touch.drag(finger, to, travel);
                a.zoom_by(k);
            } else {
                let slot = a.slot;
                a.touch.lift(finger, slot, now());
            }
        });
    }
    for k in ["mousedown", "mousemove", "mouseup"] {
        let b = a.clone();
        bind(&win(), k, move |e| {
            let mut a = b.borrow_mut();
            // Browsers follow a tap with a pretend click.
            if a.touch.on {
                return;
            }
            let e = e.unchecked_into::<MouseEvent>();
            a.mouse = V(e.client_x() as f32, e.client_y() as f32);
            if a.id == 0 || a.manual || e.button() != 0 {
                return;
            }
            if k == "mousedown" && a.stop.is_none() {
                a.fire = true;
                a.click = true;
            } else if k == "mouseup" {
                a.fire = false;
            }
        });
    }
    let frame = Rc::new(RefCell::new(None::<Closure<dyn FnMut()>>));
    let f = frame.clone();
    *frame.borrow_mut() = Some(Closure::new(move || {
        let mut a = a.borrow_mut();
        a.frame(&mut render, &canvas);
        if now() - a.last >= 0.029 || a.click || a.special || a.touch.waiting() {
            a.send(&socket.borrow());
            a.last = now();
        }
        let _ =
            win().request_animation_frame(f.borrow().as_ref().unwrap().as_ref().unchecked_ref());
    }));
    win().request_animation_frame(frame.borrow().as_ref().unwrap().as_ref().unchecked_ref())?;
    Ok(())
}

/// Sculpts the champions from new instructions and holds one up to look at:
/// number, turn, tilt, closeness, then the head's yaw and pitch and the blink.
#[cfg(feature = "atelier")]
#[wasm_bindgen]
pub fn atelier(src: String, see: Vec<f32>) {
    SKETCH.with_borrow_mut(|s| *s = Some((Some(src).filter(|s| !s.is_empty()), see)));
}
#[cfg(feature = "atelier")]
thread_local! {
    static SKETCH: RefCell<Option<(Option<String>, Vec<f32>)>> = const { RefCell::new(None) };
}
#[cfg(feature = "atelier")]
fn atelier_frame(r: &mut Render, canvas: &HtmlCanvasElement) -> bool {
    SKETCH.with_borrow_mut(|s| {
        let Some((src, see)) = s else { return false };
        if let Some(src) = src.take() {
            r.resculpt(&src);
        }
        let star = render::Champion {
            hero: see[0] as u8,
            turn: see[1],
            tilt: see[2],
            close: see[3],
            gaze: (see[4], see[5]),
            blink: see[6],
            ..Default::default()
        };
        let (w, h) = (canvas.client_width(), canvas.client_height());
        if canvas.width() != w as u32 * 2 {
            canvas.set_width(w as u32 * 2);
            canvas.set_height(h as u32 * 2);
        }
        r.studio(&star, V(w as f32, h as f32), 0.4);
        r.rehearse(0.08);
        true
    })
}
