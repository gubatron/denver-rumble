// The announcer. Recorded lines live in web/voice, see client/assets/announcer.py.
use rumble_sim::{HEROES, HZ, Level, Phase, Player, V};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{AudioBuffer, AudioBufferSourceNode, AudioContext, AudioNode, GainNode, Response};
/// Lines for 2 to 10 kills in a row, then the extras, the quick kills and the deaths.
/// El León shouts his own, in his own voice.
const LINES: usize = CASTS + rumble_sim::MOVES.len() - 1;
/// The names of the signature moves, in the order of `MOVES`.
const CASTS: usize = PAPERS + crate::ending::PAGES;
/// The front pages at the end of the campaign.
pub const PAPERS: usize = DEATHS + 28;
const DEATHS: usize = QUIPS + 6;
const QUIPS: usize = 13;
const UNSTOPPABLE: usize = 9;
pub const INVINCIBLE: usize = 10;
/// Somebody burned to death.
pub const BURNED: usize = 11;
/// The long shout that sometimes takes the place of a joke about your death.
pub const FAAAH: usize = 12;
/// Kills this many ticks apart are quick.
const QUICK: u32 = 4 * rumble_sim::HZ;
type Clips = Rc<RefCell<Vec<Option<AudioBuffer>>>>;
/// Lines are decoded up front, because phones only let an audio element start
/// during a tap.
pub struct Announcer {
    clips: Clips,
    to: AudioNode,
    speaking: Option<AudioBufferSourceNode>,
}
/// The line for a streak. Past ten there is one line for everything.
pub fn line(streak: u32) -> Option<usize> {
    match streak {
        0 | 1 => None,
        2..=10 => Some(streak as usize - 2),
        _ => Some(UNSTOPPABLE),
    }
}
/// The announcer's line for the move of a champion, counted from one. None for the
/// champion who shouts it himself, see `BATTLE_CRY`.
pub fn cast(hero: u8) -> Option<usize> {
    (hero != LION).then(|| CASTS + usize::from(hero.max(1)) - 1)
}
fn file(line: usize) -> String {
    match line {
        UNSTOPPABLE => "voice/unstoppable.mp3".into(),
        INVINCIBLE => "voice/invincible.mp3".into(),
        BURNED => "voice/burn.mp3".into(),
        FAAAH => "voice/faaah.mp3".into(),
        n if n >= CASTS => format!("voice/move{}.mp3", n - CASTS + 1),
        n if n >= PAPERS => format!("voice/paper{}.mp3", n - PAPERS + 1),
        n if n >= DEATHS => format!("voice/death{}.mp3", n - DEATHS + 1),
        n if n >= QUIPS => format!("voice/quick{}.mp3", n - QUIPS + 1),
        n => format!("voice/{}.mp3", n + 2),
    }
}
/// When a joke that would tire quickly was last told.
#[derive(Default)]
pub struct Rest(Option<u32>);
impl Rest {
    /// True once every `gap` ticks. A new round starts its clock over.
    pub fn over(&mut self, tick: u32, gap: u32) -> bool {
        let ready = self.0.is_none_or(|last| tick < last || tick - last >= gap);
        if ready {
            self.0 = Some(tick);
        }
        ready
    }
}
/// Whether this death gets the shout: two in three, and never three without it.
/// `roll` is a random number from 0 to 1, `quiet` how many deaths went without.
pub fn faaah(quiet: &mut u32, roll: f64) -> bool {
    let now = *quiet > 1 || roll < 0.63;
    *quiet = if now { 0 } else { *quiet + 1 };
    now
}
/// Whether a kill at `tick` came right after the one at `last`.
pub fn quick(last: Option<u32>, tick: u32) -> bool {
    last.and_then(|t| tick.checked_sub(t))
        .is_some_and(|gap| gap <= QUICK)
}
/// Jokes in shuffled order. None repeats until all have been used.
#[derive(Default)]
pub struct Jokes {
    first: usize,
    script: &'static str,
    order: Vec<usize>,
}
impl Jokes {
    /// For dying.
    pub fn deaths() -> Self {
        Self::new(DEATHS, include_str!("../assets/deaths.txt"))
    }
    /// For kills in quick succession.
    pub fn quips() -> Self {
        Self::new(QUIPS, include_str!("../assets/quips.txt"))
    }
    fn new(first: usize, script: &'static str) -> Self {
        Self {
            first,
            script,
            order: Vec::new(),
        }
    }
    /// The next line and its words. `random` returns numbers from 0 to 1.
    pub fn next(&mut self, random: impl Fn() -> f64) -> (usize, &'static str) {
        if self.order.len() < 2 {
            // The line kept back goes on top, so a new round never repeats it.
            let mut order: Vec<_> = (0..self.script.lines().count())
                .filter(|n| !self.order.contains(n))
                .collect();
            for i in (1..order.len()).rev() {
                order.swap(i, (random() * (i + 1) as f64) as usize % (i + 1));
            }
            order.append(&mut self.order);
            self.order = order;
        }
        let n = self.order.pop().unwrap_or(0);
        let text = self.script.lines().nth(n);
        (self.first + n, text.unwrap_or_default())
    }
}
fn load(ctx: &AudioContext, file: &str, keep: impl FnOnce(AudioBuffer) + 'static) {
    let ctx = ctx.clone();
    let decode = Closure::once_into_js(move |bytes: JsValue| {
        let keep = Closure::once_into_js(move |clip: JsValue| {
            if let Ok(clip) = clip.dyn_into() {
                keep(clip);
            }
        });
        if let Ok(p) = ctx.decode_audio_data(bytes.unchecked_ref()) {
            then(&p, &keep);
        }
    });
    let read = Closure::once_into_js(move |r: JsValue| {
        if let Ok(p) = r.unchecked_into::<Response>().array_buffer() {
            then(&p, &decode);
        }
    });
    if let Some(w) = web_sys::window() {
        then(&w.fetch_with_str(file), &read);
    }
}
/// A line that fails to load is skipped, so failures are ignored.
pub fn then(p: &js_sys::Promise, f: &JsValue) {
    let ignore = Closure::once_into_js(|| {});
    let _ = js_sys::Reflect::get(p, &"then".into())
        .ok()
        .and_then(|g| g.dyn_into::<js_sys::Function>().ok())
        .and_then(|g| g.call2(p, f, &ignore).ok());
}
impl Announcer {
    /// `to` is the shared limiter, so gunfire dips while the announcer shouts.
    pub fn new(ctx: &AudioContext, to: &AudioNode) -> Self {
        let clips: Clips = Rc::new(RefCell::new(vec![None; LINES]));
        for n in 0..LINES {
            let clips = clips.clone();
            load(ctx, &file(n), move |clip| {
                clips.borrow_mut()[n] = Some(clip)
            });
        }
        Self {
            clips,
            to: to.clone(),
            speaking: None,
        }
    }
    /// A new line cuts off the previous one.
    pub fn say(&mut self, ctx: &AudioContext, line: usize) {
        if let Some(old) = self.speaking.take() {
            let _ = old.disconnect();
        }
        let clips = self.clips.borrow();
        let (Some(clip), Ok(source)) = (&clips[line], ctx.create_buffer_source()) else {
            return;
        };
        source.set_buffer(Some(clip));
        let _ = source.connect_with_audio_node(&self.to);
        let _ = source.start();
        self.speaking = Some(source);
    }
}
/// Kills of one player this close together count as one stroke.
const STROKE: u32 = 3 * HZ / 2;
/// What each champion can say, and each boss: a greeting, two taunts and last words.
const REMARKS: usize = 4;
/// Ticks between the taunts of a boss.
const TAUNT: u32 = 15 * HZ;
/// El León, who has something to say about every single kill.
const LION: u8 = 6;
/// What he shouts as he throws his chainsaw.
pub const BATTLE_CRY: &str = "Hero6-5";
/// Too far away to hear another champion.
const EARSHOT: f32 = 24.;
/// The recorded words of `name`. See client/assets/characters.py.
pub fn words(name: &str) -> Option<&'static str> {
    include_str!("../assets/characters.txt")
        .lines()
        .filter_map(|l| l.split_once('|'))
        .find(|(n, _)| *n == name)
        .and_then(|(_, rest)| rest.split_once('|'))
        .map(|(_, text)| text)
}
fn boss(level: Level, n: usize) -> String {
    format!("{level:?}{n}")
}
fn champion(hero: u8, n: usize) -> String {
    format!("Hero{hero}-{n}")
}
/// The bosses and the champions. Their lines are fetched when somebody who might say
/// them is around, because all of them together would fill the memory of a phone.
pub struct Cast {
    clips: Rc<RefCell<HashMap<String, AudioBuffer>>>,
    wanted: HashSet<String>,
    to: AudioNode,
    /// A boss and a champion can talk at the same time.
    talking: [Option<AudioBufferSourceNode>; 2],
}
impl Cast {
    pub fn new(to: &AudioNode) -> Self {
        Self {
            clips: Rc::default(),
            wanted: HashSet::new(),
            to: to.clone(),
            talking: [None, None],
        }
    }
    /// Get ready for this place and these champions, and forget the others.
    pub fn prepare(&mut self, ctx: &AudioContext, stage: Option<Level>, players: &[Player]) {
        let mut heroes = [false; HEROES.len() + 1];
        for p in players {
            if let Some(h) = heroes.get_mut(usize::from(p.hero)) {
                *h = true;
            }
        }
        let mut wanted: HashSet<String> = (1..heroes.len())
            .filter(|&h| heroes[h])
            .flat_map(|h| (1..=REMARKS).map(move |n| champion(h as u8, n)))
            .collect();
        if heroes[usize::from(LION)] {
            wanted.insert(BATTLE_CRY.into());
        }
        if let Some(level) = stage {
            wanted.extend((1..=REMARKS).map(|n| boss(level, n)));
            if level == Level::Capitol {
                wanted.extend(["Secretary1".into(), "Secretary2".into()]);
            }
        }
        if wanted == self.wanted {
            return;
        }
        self.clips.borrow_mut().retain(|n, _| wanted.contains(n));
        for name in wanted.difference(&self.wanted).cloned() {
            let clips = self.clips.clone();
            load(ctx, &format!("voice/cast/{name}.mp3"), move |clip| {
                clips.borrow_mut().insert(name, clip);
            });
        }
        self.wanted = wanted;
    }
    /// `seat` is 0 for bosses and 1 for champions.
    pub fn say(&mut self, ctx: &AudioContext, name: &str, seat: usize, volume: f32) {
        if let Some(old) = self.talking[seat].take() {
            let _ = old.disconnect();
        }
        let clips = self.clips.borrow();
        let (Some(clip), Ok(source), Ok(gain)) = (
            clips.get(name),
            ctx.create_buffer_source(),
            ctx.create_gain(),
        ) else {
            return;
        };
        let gain: GainNode = gain;
        gain.gain().set_value(volume);
        source.set_buffer(Some(clip));
        let _ = source.connect_with_audio_node(&gain);
        let _ = gain.connect_with_audio_node(&self.to);
        let _ = source.start();
        self.talking[seat] = Some(source);
    }
}
/// Decides when the boss of a stage says something.
#[derive(Default)]
pub struct Villain {
    phase: Option<Phase>,
    next: u32,
    taunts: usize,
    aide: bool,
}
impl Villain {
    /// The line to say now. `aide` is whether the mini-boss is standing.
    pub fn speak(&mut self, level: Level, phase: Phase, tick: u32, aide: bool) -> Option<String> {
        let was = self.phase.replace(phase);
        let had = std::mem::replace(&mut self.aide, aide);
        // Whoever joins midway hears the next line.
        let was = was?;
        if was != phase {
            self.next = tick + TAUNT;
            match (was, phase) {
                (_, Phase::Boss) => return Some(boss(level, 1)),
                (Phase::Boss, Phase::Won | Phase::Moving) => return Some(boss(level, REMARKS)),
                _ => {}
            }
        }
        if level == Level::Capitol && aide != had && matches!(phase, Phase::Wave | Phase::Objective)
        {
            return Some(if aide { "Secretary1" } else { "Secretary2" }.into());
        }
        if phase == Phase::Boss && tick >= self.next {
            self.next = tick + TAUNT;
            self.taunts += 1;
            return Some(boss(level, 2 + self.taunts % 2));
        }
        None
    }
}
/// Notices champions who take out two or more at a stroke. One is enough for El León.
#[derive(Default)]
pub struct Boasts {
    /// Kills of each player, and when the last one was.
    tally: HashMap<u32, (u32, Option<u32>)>,
    /// The last remark of each champion.
    said: [usize; HEROES.len() + 1],
    mine: Rest,
    others: Rest,
}
impl Boasts {
    /// Who boasts now, with which line, and how loudly. `me` goes before everyone else.
    pub fn hear(
        &mut self,
        players: &[Player],
        me: u32,
        ear: V,
        tick: u32,
        gap: u32,
        random: impl Fn() -> f64,
    ) -> Option<(u32, String, f32)> {
        self.tally
            .retain(|id, _| players.iter().any(|p| p.id == *id));
        let mut best: Option<(&Player, f32)> = None;
        for p in players.iter().filter(|p| p.hero != 0) {
            let Some((kills, last)) = self.tally.insert(p.id, (p.kills, None)) else {
                continue;
            };
            let new = p.kills.saturating_sub(kills);
            let last = last.filter(|t| *t <= tick && p.kills >= kills);
            let stroke =
                new > 1 || new == 1 && (p.hero == LION || last.is_some_and(|t| tick - t <= STROKE));
            let when = if new > 0 { Some(tick) } else { last };
            self.tally.insert(p.id, (p.kills, when));
            let far = if p.id == me { 0. } else { (p.p - ear).len() };
            if stroke && p.dead == 0 && far < EARSHOT && best.is_none_or(|b| far < b.1) {
                best = Some((p, far));
            }
        }
        let (p, far) = best?;
        let mine = p.id == me;
        let rest = if mine {
            &mut self.mine
        } else {
            &mut self.others
        };
        if usize::from(p.hero) >= self.said.len()
            || !rest.over(tick, if mine { gap } else { gap * 2 })
        {
            return None;
        }
        // Any remark but the last one. El León comes back to his motto half of the time.
        let said = &mut self.said[usize::from(p.hero)];
        let step = 1 + (random() * (REMARKS - 1) as f64) as usize % (REMARKS - 1);
        *said = if p.hero == LION && *said != 0 && random() < 0.5 {
            0
        } else {
            (*said + step) % REMARKS
        };
        let volume = if mine {
            1.
        } else {
            0.75 * (1. - far / EARSHOT * 0.7)
        };
        Some((p.id, champion(p.hero, *said + 1), volume))
    }
}
#[test]
fn everyone_has_recorded_words() {
    let stages = rumble_sim::CAMPAIGN
        .iter()
        .flat_map(|&l| [Some(l), rumble_sim::stage(l).then]);
    let mut names: Vec<_> = stages
        .flatten()
        .flat_map(|l| (1..=REMARKS).map(move |n| boss(l, n)))
        .chain((1..=HEROES.len()).flat_map(|h| (1..=REMARKS).map(move |n| champion(h as u8, n))))
        .chain(["Secretary1", "Secretary2", BATTLE_CRY].map(str::to_owned))
        .collect();
    for name in &names {
        assert!(words(name).is_some_and(|w| !w.is_empty()), "{name}");
        let path = format!(
            "{}/../web/voice/cast/{name}.mp3",
            env!("CARGO_MANIFEST_DIR")
        );
        assert!(std::path::Path::new(&path).exists(), "{path}");
    }
    names.sort();
    names.dedup();
    let script = include_str!("../assets/characters.txt");
    assert_eq!(script.lines().count(), names.len());
}
#[test]
fn a_boss_greets_taunts_and_says_goodbye() {
    let mut v = Villain::default();
    let mut at = |phase, tick| v.speak(Level::Zoo, phase, tick, false);
    assert_eq!(at(Phase::Objective, 0), None);
    assert_eq!(at(Phase::Boss, 10).as_deref(), Some("Zoo1"));
    assert_eq!(at(Phase::Boss, 11), None);
    let a = at(Phase::Boss, 10 + TAUNT);
    let b = at(Phase::Boss, 10 + 2 * TAUNT);
    assert!(
        a != b
            && [&a, &b]
                .iter()
                .all(|l| matches!(l.as_deref(), Some("Zoo2" | "Zoo3")))
    );
    assert_eq!(at(Phase::Won, 2000).as_deref(), Some("Zoo4"));
    assert_eq!(at(Phase::Gather, 2100), None);
    let mut v = Villain::default();
    let mut at = |aide| v.speak(Level::Capitol, Phase::Wave, 5, aide);
    assert_eq!((at(false), at(true).as_deref()), (None, Some("Secretary1")));
    assert_eq!(at(false).as_deref(), Some("Secretary2"));
}
#[test]
fn champions_boast_about_two_kills_at_a_stroke() {
    let who = |id, kills, x| Player {
        id,
        kills,
        hero: 3,
        p: V(x, 0.),
        ..Default::default()
    };
    let mut b = Boasts::default();
    let mut hear = |players: &[Player], tick| {
        b.hear(players, 1, V(0., 0.), tick, 5 * HZ, || 0.5)
            .map(|x| x.0)
    };
    // Joining a match where somebody already has kills is no news.
    assert_eq!(hear(&[who(1, 7, 0.), who(2, 0, 9.)], 10), None);
    assert_eq!(hear(&[who(1, 8, 0.), who(2, 0, 9.)], 20), None);
    assert_eq!(hear(&[who(1, 9, 0.), who(2, 2, 9.)], 20 + STROKE), Some(1));
    // Both have to rest, too slow does not count, and far away nobody hears it.
    assert_eq!(hear(&[who(1, 11, 0.), who(2, 2, 9.)], 90), None);
    assert_eq!(hear(&[who(1, 11, 0.), who(2, 4, 9.)], 100), Some(2));
    assert_eq!(hear(&[who(1, 12, 0.), who(2, 4, 9.)], 900), None);
    assert_eq!(hear(&[who(1, 13, 0.), who(2, 4, 9.)], 901 + STROKE), None);
    assert_eq!(hear(&[who(1, 13, 0.), who(2, 9, 40.)], 2000), None);
    // A new round starts from zero.
    assert_eq!(hear(&[who(1, 1, 0.)], 5), None);
    assert_eq!(hear(&[who(1, 3, 0.)], 6), Some(1));
}
#[test]
fn el_leon_comments_on_single_kills_and_shouts_his_own_move() {
    let seed = std::cell::Cell::new(7u32);
    let random = || {
        seed.set(
            seed.get()
                .wrapping_mul(1_664_525)
                .wrapping_add(1_013_904_223),
        );
        f64::from(seed.get()) / 4_294_967_296.
    };
    let who = |kills| Player {
        id: 1,
        kills,
        hero: LION,
        ..Default::default()
    };
    let mut b = Boasts::default();
    let mut said = Vec::new();
    for n in 0..200 {
        let heard = b.hear(&[who(n)], 1, V(0., 0.), n * 10 * HZ, 6 * HZ, random);
        assert_eq!(heard.is_some(), n > 0);
        said.extend(heard.map(|x| x.1));
    }
    assert!(said.windows(2).all(|w| w[0] != w[1]));
    let times = |n| said.iter().filter(|s| **s == champion(LION, n)).count();
    assert!((60..110).contains(&times(1)), "{}", times(1));
    assert!((2..=REMARKS).all(|n| times(n) > 15));
    assert_eq!(
        rumble_sim::HEROES.iter().position(|h| *h == "El León"),
        Some(usize::from(LION) - 1)
    );
    assert_eq!((cast(LION), cast(1)), (None, Some(CASTS)));
}
#[test]
fn every_streak_has_a_recorded_line() {
    assert_eq!(line(1), None);
    assert_eq!(line(2), Some(0));
    assert_eq!(line(10), Some(8));
    assert_eq!(line(11), Some(UNSTOPPABLE));
    assert_eq!(line(99), Some(UNSTOPPABLE));
    for n in 0..LINES {
        let path = format!("{}/../web/{}", env!("CARGO_MANIFEST_DIR"), file(n));
        assert!(std::path::Path::new(&path).exists(), "{path}");
    }
}
#[test]
fn jokes_do_not_repeat_until_all_were_told() {
    let seed = std::cell::Cell::new(7u32);
    let random = || {
        seed.set(
            seed.get()
                .wrapping_mul(1_664_525)
                .wrapping_add(1_013_904_223),
        );
        seed.get() as f64 / 4_294_967_296.
    };
    let mut jokes = Jokes::deaths();
    let told: Vec<_> = (0..200).map(|_| jokes.next(random)).collect();
    assert!(told.iter().all(|(_, text)| !text.is_empty()));
    assert_eq!(
        include_str!("../assets/deaths.txt").lines().count(),
        PAPERS - DEATHS
    );
    assert_eq!(
        include_str!("../assets/quips.txt").lines().count(),
        DEATHS - QUIPS
    );
    let mut quips = Jokes::quips();
    assert!((0..50).all(|_| (QUIPS..DEATHS).contains(&quips.next(random).0)));
    for next in told.windows(PAPERS - DEATHS - 1) {
        let unique: std::collections::HashSet<_> = next.iter().map(|j| j.0).collect();
        assert!(unique.len() > (PAPERS - DEATHS) / 2);
        assert!(next.windows(2).all(|w| w[0] != w[1]));
    }
    let first: std::collections::HashSet<_> = told[..PAPERS - DEATHS].iter().collect();
    assert_eq!(first.len(), PAPERS - DEATHS);
}
#[test]
fn two_thirds_of_the_deaths_get_the_shout() {
    let (mut quiet, mut count, mut seed) = (0, 0, 7u32);
    for _ in 0..4000 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        count += u32::from(faaah(&mut quiet, f64::from(seed) / 4_294_967_296.));
        assert!(quiet < 3);
    }
    assert!((2550..=2800).contains(&count), "{count}");
}
#[test]
fn quick_kills_and_rests_are_timed() {
    assert!(!quick(None, 50));
    assert!(quick(Some(100), 100 + QUICK));
    assert!(!quick(Some(100), 101 + QUICK));
    // The clock starts over with each round.
    assert!(!quick(Some(9000), 30));
    let mut rest = Rest::default();
    assert!(rest.over(10, 90));
    assert!(!rest.over(99, 90));
    assert!(rest.over(100, 90));
    assert!(rest.over(5, 90));
}
