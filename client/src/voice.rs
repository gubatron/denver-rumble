// The announcer. Recorded lines live in web/voice, see client/assets/announcer.py.
use web_sys::{AudioContext, AudioNode, HtmlAudioElement};
/// Lines for 2 to 10 kills in a row, then the two extras.
const LINES: usize = 11;
const UNSTOPPABLE: usize = 9;
pub const INVINCIBLE: usize = 10;
pub struct Announcer {
    lines: Vec<HtmlAudioElement>,
    speaking: usize,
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
        n => format!("voice/{}.mp3", n + 2),
    }
}
impl Announcer {
    /// `to` is the shared limiter, so gunfire dips while the announcer shouts.
    pub fn new(ctx: &AudioContext, to: &AudioNode) -> Option<Self> {
        let lines = (0..LINES)
            .map(|n| {
                let a = HtmlAudioElement::new_with_src(&file(n)).ok()?;
                a.set_preload("auto");
                let source = ctx.create_media_element_source(&a).ok()?;
                source.connect_with_audio_node(to).ok()?;
                Some(a)
            })
            .collect::<Option<_>>()?;
        Some(Self { lines, speaking: 0 })
    }
    /// A new line cuts off the previous one.
    pub fn say(&mut self, line: usize) {
        let _ = self.lines[self.speaking].pause();
        self.speaking = line;
        let a = &self.lines[line];
        a.set_current_time(0.);
        if let Ok(playing) = a.play() {
            // A line cut short rejects its promise. That is expected.
            let ignore = wasm_bindgen::closure::Closure::once_into_js(|| {});
            let _ = js_sys::Reflect::get(&playing, &"catch".into())
                .ok()
                .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
                .and_then(|f| f.call1(&playing, &ignore).ok());
        }
    }
}
use wasm_bindgen::JsCast;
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
