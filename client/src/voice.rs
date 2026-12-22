// The announcer. Recorded lines live in web/voice, see client/assets/announcer.py.
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{AudioBuffer, AudioBufferSourceNode, AudioContext, AudioNode, Response};
/// Lines for 2 to 10 kills in a row, then the two extras, then the deaths.
const LINES: usize = DEATHS + 24;
const DEATHS: usize = 11;
const UNSTOPPABLE: usize = 9;
pub const INVINCIBLE: usize = 10;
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
fn file(line: usize) -> String {
    match line {
        UNSTOPPABLE => "voice/unstoppable.mp3".into(),
        INVINCIBLE => "voice/invincible.mp3".into(),
        n if n >= DEATHS => format!("voice/death{}.mp3", n - DEATHS + 1),
        n => format!("voice/{}.mp3", n + 2),
    }
}
/// Jokes for dying, in shuffled order. None repeats until all have been used.
#[derive(Default)]
pub struct Jokes(Vec<usize>);
impl Jokes {
    /// The next line and its words. `random` returns numbers from 0 to 1.
    pub fn next(&mut self, random: impl Fn() -> f64) -> (usize, &'static str) {
        if self.0.len() < 2 {
            // The line kept back goes on top, so a new round never repeats it.
            let mut order: Vec<_> = (0..LINES - DEATHS)
                .filter(|n| !self.0.contains(n))
                .collect();
            for i in (1..order.len()).rev() {
                order.swap(i, (random() * (i + 1) as f64) as usize % (i + 1));
            }
            order.append(&mut self.0);
            self.0 = order;
        }
        let n = self.0.pop().unwrap_or(0);
        let text = include_str!("../assets/deaths.txt").lines().nth(n);
        (DEATHS + n, text.unwrap_or_default())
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
fn then(p: &js_sys::Promise, f: &JsValue) {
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
    let mut jokes = Jokes::default();
    let told: Vec<_> = (0..200).map(|_| jokes.next(random)).collect();
    assert!(told.iter().all(|(_, text)| !text.is_empty()));
    assert_eq!(
        include_str!("../assets/deaths.txt").lines().count(),
        LINES - DEATHS
    );
    for next in told.windows(LINES - DEATHS - 1) {
        let unique: std::collections::HashSet<_> = next.iter().map(|j| j.0).collect();
        assert!(unique.len() > (LINES - DEATHS) / 2);
        assert!(next.windows(2).all(|w| w[0] != w[1]));
    }
    let first: std::collections::HashSet<_> = told[..LINES - DEATHS].iter().collect();
    assert_eq!(first.len(), LINES - DEATHS);
}
