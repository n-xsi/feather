//! Lyrics of a song that doesn't exist.

use super::{sample::Sample, var};
use crate::{
    spotify::{Lane, LyricLine, Word},
    ui::prelude::*,
};

const ARABIC: [&str; 8] = [
    "يا ليل يا عين",
    "قلبي معاك في كل مكان",
    "وأنا مستني على الطريق",
    "",
    "هوا هوا هوا",
    "خدني معاك بعيد",
    "Baby, hold on to the night",
    "يا ليل يا عين",
];

const ENGLISH: [&str; 9] = [
    "When the city lights are fading out",
    "I still hear you in the static",
    "Every road I take leads back to you",
    "",
    "Hold on, hold on to the night",
    "We were never meant to say goodbye",
    "Turn it up and let the silence break",
    "Hold on, hold on to the night",
    "Running through the dark like it's daylight",
];

impl App {
    /// A song with its lyrics: Arabic, English, or those in `FEATHER_PREVIEW_LYRICS` with `|` between
    /// lines.
    pub(super) fn preview_lyrics(&mut self, s: &Sample, arabic: bool) {
        let own = var("LYRICS").unwrap_or_default();
        let own: Vec<&str> = own.split('|').filter(|l| !l.is_empty()).collect();
        let words = match () {
            _ if !own.is_empty() => own,
            _ if arabic => ARABIC.to_vec(),
            _ => ENGLISH.to_vec(),
        };
        let mut song = s.made_up[2].clone();
        if words.len() == ARABIC.len() {
            song.name = "HAWA / هوا".into();
        }
        if s.real.is_some() {
            // A made-up song shouldn't wear a real album's cover.
            song.album.iter_mut().for_each(|al| al.images.clear());
        }
        let mut lyrics = Lyrics {
            uri: song.uri.clone(),
            found: true,
            credit: vec![("LRCLIB".into(), "https://lrclib.net".into())],
            ..Default::default()
        };
        if var("LYRICS_PLAIN").is_some() {
            lyrics.plain = words.iter().map(|w| w.to_string()).collect();
        } else {
            lyrics.lines = timed(&words);
        }
        self.pb.track = Some(song);
        self.lyrics.asked_for = lyrics.uri.clone();
        self.lyrics.found = Some(lyrics);
        // Where in the song to be (in ms), playing on from there.
        if let Some(ms) = var("AT").and_then(|v| v.parse().ok()) {
            self.pb.position_ms = ms;
            self.pb.playing = var("PAUSED").is_none();
            self.pb.stamp = Instant::now();
        }
    }
}

/// Times lyrics word by word, 4 seconds a line. An empty line is a pause, the second line after it
/// has backing vocals and the one after that a second singer.
fn timed(lines: &[&str]) -> Vec<LyricLine> {
    let lane = |text: &str, start: u64, len: u64| {
        let n = text.split_inclusive(' ').count() as u64;
        let words = text.split_inclusive(' ').enumerate().map(|(i, w)| {
            let at = |k: u64| start + len * k / n;
            Word { start: at(i as u64), end: at(i as u64 + 1), text: w.into() }
        });
        Lane { text: text.into(), words: words.collect() }
    };
    let mut at = 6000;
    let mut since = usize::MAX;
    let mut out = Vec::new();
    for l in lines {
        if l.is_empty() {
            at += 8000;
            since = 0;
            continue;
        }
        since = since.saturating_add(1);
        out.push(LyricLine {
            start: at,
            end: at + 3600,
            main: lane(l, at, 3200),
            back: (since == 2).then(|| lane("(never meant to)", at + 1800, 1600)),
            second: since == 3,
        });
        at += 4000;
    }
    out
}
