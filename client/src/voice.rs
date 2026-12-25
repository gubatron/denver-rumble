// The announcer. Recorded lines live in web/voice, see client/assets/announcer.py.
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{AudioBuffer, AudioBufferSourceNode, AudioContext, AudioNode, Response};
/// Lines for 2 to 10 kills in a row, then the extras, the quick kills and the deaths.
const LINES: usize = CASTS + rumble_sim::MOVES.len();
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
/// The line for the move of a champion, counted from one.
pub fn cast(hero: u8) -> usize {
    CASTS + usize::from(hero.max(1)) - 1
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
/// Whether this death gets the shout: one in four on average, never two in a row.
/// `roll` is a random number from 0 to 1.
pub fn faaah(last: &mut bool, roll: f64) -> bool {
    // A third of the deaths that may have it come to a quarter of all.
    *last = !*last && roll < 1. / 3.;
    *last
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
fn load(ctx: &AudioContext, clips: &Clips, n: usize) {
    let (ctx, clips) = (ctx.clone(), clips.clone());
    let decode = Closure::once_into_js(move |bytes: JsValue| {
        let keep = Closure::once_into_js(move |clip: JsValue| {
            clips.borrow_mut()[n] = clip.dyn_into().ok();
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
        then(&w.fetch_with_str(&file(n)), &read);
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
        let clips = Rc::new(RefCell::new(vec![None; LINES]));
        for n in 0..LINES {
            load(ctx, &clips, n);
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
fn a_quarter_of_the_deaths_get_the_shout() {
    let (mut last, mut before, mut count, mut seed) = (false, false, 0, 7u32);
    for _ in 0..4000 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let now = faaah(&mut last, f64::from(seed) / 4_294_967_296.);
        assert!(!(now && before));
        count += u32::from(now);
        before = now;
    }
    assert!((900..=1100).contains(&count), "{count}");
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
