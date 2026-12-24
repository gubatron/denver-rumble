//! Renders the soundtrack: `cargo run --release -p rumble-tunes -- OUT [song numbers]`.
//!
//! Every song is code: the instruments are synthesized, the parts are written out as notes and
//! the mix is a mixing desk with automation. ffmpeg packs the result as web/music/N.m4a.
mod drums;
mod dsp;
mod songs;
mod studio;
mod synth;
use dsp::*;
use std::io::Write;
use std::process::{Command, Stdio};

/// The end of the file repeats this much of the start of the loop. The player jumps back
/// somewhere inside, so nothing depends on how a decoder pads the file.
const REPEAT: f32 = 0.6;

/// Cuts the tape to intro + loop + REPEAT and makes the end run into the start of the loop.
fn finish(s: &studio::Song, b: &Stereo) -> Stereo {
    let bar = 16. * s.six() as f64 * SR as f64;
    // Whole samples at the final rate, so the two ends match to the last detail.
    let whole = |bars: usize| (bars as f64 * bar / 2.).round() as usize * 2;
    let begin = whole(s.intro);
    let end = begin + whole(s.bars);
    let more = (REPEAT * SR) as usize;
    let first = whole(s.skip);
    let fade = 0.08 * SR;

    [0, 1].map(|e| {
        let mut x = b[e][..end + more].to_vec();
        for i in 0..more {
            let k = (i as f32 / fade).min(1.);
            x[end + i] = mix(x[end + i], b[e][begin + i], k);
        }
        x.split_off(first)
    })
}
fn save(b: &Stereo, to: &str) {
    let (l, r) = (halve(&b[0]), halve(&b[1]));
    let mut raw = Vec::with_capacity(l.len() * 8);
    for (l, r) in l.iter().zip(&r) {
        raw.extend(l.to_le_bytes());
        raw.extend(r.to_le_bytes());
    }
    let mut p = Command::new("ffmpeg")
        .args("-y -loglevel error -f f32le -ar 48000 -ac 2 -i - -map_metadata -1".split(' '))
        .args(if to.ends_with("m4a") {
            &[
                "-c:a",
                "aac_at",
                "-aac_at_mode",
                "cvbr",
                "-b:a",
                "128k",
                "-movflags",
                "+faststart",
            ][..]
        } else {
            &["-c:a", "pcm_f32le"]
        })
        .arg(to)
        .stdin(Stdio::piped())
        .spawn()
        .expect("ffmpeg with aac_at (macOS)");
    p.stdin.take().unwrap().write_all(&raw).unwrap();
    assert!(p.wait().unwrap().success());
}
fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or("web/music".into());
    std::fs::create_dir_all(&out).unwrap();
    let mut wanted: Vec<usize> = args.map(|a| a.parse().unwrap()).collect();
    if wanted.is_empty() {
        wanted = (0..songs::ALL.len()).collect();
    }
    let queue = std::sync::Mutex::new(wanted);
    std::thread::scope(|scope| {
        for _ in 0..3 {
            scope.spawn(|| {
                loop {
                    let Some(n) = queue.lock().unwrap().pop() else {
                        return;
                    };
                    let (song, desk, target) = songs::ALL[n]();
                    let log = desk.log.clone();
                    let b = finish(&song, &desk.master(target));
                    save(&b, &format!("{out}/{n}.m4a"));
                    println!(
                        "{n}: {} bpm, {}+{} bars, {:.1} s, {:.1} LUFS\n   {log}",
                        song.bpm,
                        song.intro - song.skip,
                        song.bars,
                        b[0].len() as f32 / SR,
                        loudness(&b)
                    );
                }
            });
        }
    });
}
