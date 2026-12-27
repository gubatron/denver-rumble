// Plays the soundtrack. The `tunes` crate renders the songs into web/music.
use crate::voice::then;
use rumble_sim::TRACKS;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use web_sys::{
    AudioBuffer, AudioBufferSourceNode, AudioContext, AudioNode, AudioParam, GainNode, Response,
};

/// The bars before the loop and the bars that repeat, as in `tunes/src/songs`.
struct Song {
    bpm: f64,
    intro: f64,
    bars: f64,
}
const fn song(bpm: f64, intro: f64, bars: f64) -> Song {
    Song { bpm, intro, bars }
}
const SONGS: [Song; TRACKS.len()] = [
    song(126., 4., 72.),
    song(128., 4., 72.),
    song(121., 4., 72.),
    song(122., 4., 64.),
    song(127., 4., 72.),
    song(108., 4., 64.),
    song(124., 4., 72.),
    song(124., 4., 72.),
    song(132., 4., 64.),
    song(122., 4., 32.),
];
/// After the loop each file repeats this many seconds of its start. The jump back happens
/// in the middle of that, so the padding a decoder adds cannot be heard.
const REPEAT: f64 = 0.6;
impl Song {
    /// Start and end of the loop, in seconds.
    fn turn(&self) -> (f64, f64) {
        let bar = 240. / self.bpm;
        let start = self.intro * bar + REPEAT / 2.;
        (start, start + self.bars * bar)
    }
}
fn file(track: usize) -> String {
    format!("music/{track}.m4a")
}
/// A song being fetched or waiting to play. A decoded song is big, so at most two are kept.
struct Record {
    track: usize,
    sound: Option<AudioBuffer>,
}
type Shelf = Rc<RefCell<Option<Record>>>;
/// A song that fails to load is silence, so failures are ignored.
fn load(ctx: &AudioContext, shelf: &Shelf, track: usize) {
    *shelf.borrow_mut() = Some(Record { track, sound: None });
    let (ctx, shelf) = (ctx.clone(), shelf.clone());
    let decode = Closure::once_into_js(move |bytes: JsValue| {
        // Another song was asked for while this one was on its way.
        if !holds(&shelf, track) {
            return;
        }
        let keep = Closure::once_into_js(move |sound: JsValue| {
            if holds(&shelf, track) {
                let sound = sound.dyn_into().ok();
                *shelf.borrow_mut() = Some(Record { track, sound });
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
        then(&w.fetch_with_str(&file(track)), &read);
    }
}
fn holds(shelf: &Shelf, track: usize) -> bool {
    shelf.borrow().as_ref().is_some_and(|r| r.track == track)
}
fn slide(p: &AudioParam, to: f32, at: f64, seconds: f64) {
    let _ = p.set_target_at_time(to, at, seconds);
}
pub struct Deck {
    out: GainNode,
    shelf: Shelf,
    /// A song that has to start without a delay.
    spare: Shelf,
    /// The song on air, with its own fader.
    playing: Option<(AudioBufferSourceNode, GainNode)>,
    track: Option<usize>,
    level: f32,
}
impl Deck {
    pub fn new(ctx: &AudioContext, to: &AudioNode) -> Result<Self, JsValue> {
        let out = ctx.create_gain()?;
        out.gain().set_value(0.);
        out.connect_with_audio_node(to)?;
        Ok(Self {
            out,
            shelf: Shelf::default(),
            spare: Shelf::default(),
            playing: None,
            track: None,
            level: 0.,
        })
    }
    fn stop(&mut self, now: f64) {
        if let Some((source, fader)) = self.playing.take() {
            slide(&fader.gain(), 0., now, 0.25);
            #[allow(deprecated)]
            let _ = source.stop_with_when(now + 1.5);
        }
    }
    fn start(
        &mut self,
        ctx: &AudioContext,
        track: usize,
        sound: &AudioBuffer,
    ) -> Result<(), JsValue> {
        let source = ctx.create_buffer_source()?;
        source.set_buffer(Some(sound));
        let (from, to) = SONGS[track].turn();
        source.set_loop(true);
        source.set_loop_start(from);
        source.set_loop_end(to);
        let fader = ctx.create_gain()?;
        source.connect_with_audio_node(&fader)?;
        fader.connect_with_audio_node(&self.out)?;
        source.start()?;
        self.playing = Some((source, fader));
        Ok(())
    }
    /// Call often. Fetches the song when it is first needed and starts it when it is ready.
    /// `next` is a song to have ready for later.
    pub fn schedule(
        &mut self,
        ctx: &AudioContext,
        track: usize,
        next: Option<usize>,
        mute: bool,
        pause: bool,
    ) {
        let track = track % SONGS.len();
        let now = ctx.current_time();
        let level = match (mute, pause) {
            (true, _) => 0.,
            (_, true) => 0.19,
            _ => 0.32,
        };
        if self.level != level {
            slide(&self.out.gain(), level, now, 0.04);
            self.level = level;
        }
        if self.track != Some(track) {
            self.stop(now);
            // Whoever plays without music does not have to download it.
            *self.shelf.borrow_mut() = None;
            self.track = (!mute).then_some(track);
            if holds(&self.spare, track) {
                std::mem::swap(&mut self.shelf, &mut self.spare);
            } else if !mute {
                load(ctx, &self.shelf, track);
            }
        }
        match next.filter(|_| !mute) {
            Some(n) if !holds(&self.spare, n) => load(ctx, &self.spare, n),
            None => *self.spare.borrow_mut() = None,
            _ => {}
        }
        if self.playing.is_none() {
            // The source keeps the sound from here on.
            let sound = self
                .shelf
                .borrow_mut()
                .as_mut()
                .and_then(|r| r.sound.take());
            if let Some(sound) = sound {
                let _ = self.start(ctx, track, &sound);
            }
        }
    }
}
#[test]
fn every_song_has_a_file_of_the_right_length() {
    for (n, song) in SONGS.iter().enumerate() {
        let path = format!("{}/../web/{}", env!("CARGO_MANIFEST_DIR"), file(n));
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        assert!(bytes.len() < 3_000_000, "{path} is too big to download");
        // The movie header: version, two dates, ticks per second and the length in ticks.
        let at = bytes.windows(4).position(|w| w == b"mvhd").unwrap() + 4;
        let number =
            |i: usize| u32::from_be_bytes(bytes[at + i..at + i + 4].try_into().unwrap()) as f64;
        assert_eq!(bytes[at], 0, "{path}: a longer header than expected");
        let seconds = number(16) / number(12);
        let (start, end) = song.turn();
        assert!(
            (seconds - end - REPEAT / 2.).abs() < 0.08,
            "{path}: {seconds}"
        );
        assert!(start > REPEAT && start < end);
    }
}
