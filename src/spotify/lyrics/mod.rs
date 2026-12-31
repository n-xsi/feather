//! Lyrics: asked of several services at once, the best answer kept. Lyrics timed word by word
//! beat ones timed line by line, which beat plain text.
//!
//! Each service is sent the song's title, artist, album and length, and Unison and Spotify its
//! Spotify id; nothing else.

mod formats;
mod lookup;
mod services;

use serde::{Deserialize, Serialize};
use services::lrclib;

/// How good some lyrics are; see `Lyrics::rank`.
type Rank = u8;

/// Song lyrics: `lines` when they're timed, else `plain`.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Lyrics {
    pub uri: String,
    pub found: bool,
    pub instrumental: bool,
    pub lines: Vec<LyricLine>,
    pub plain: Vec<String>,
    /// Where they're from: names and links.
    pub credit: Vec<(String, String)>,
    /// Which lookup found these (see `lookup::LOOKUP`).
    pub lookup: u32,
    /// Not every service could be asked.
    pub incomplete: bool,
    /// Timed lines as saved before 0.5.3: (start ms, line).
    #[serde(skip_serializing)]
    pub synced: Vec<(u64, String)>,
}

/// A timed line; times are in milliseconds.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LyricLine {
    pub start: u64,
    /// 0 if it isn't known.
    pub end: u64,
    pub main: Lane,
    /// Backing vocals sung along with it.
    pub back: Option<Lane>,
    /// Sung by the second of two singers.
    pub second: bool,
}

/// Text, and the times of its words if they're known (their texts joined are the whole text).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Lane {
    pub text: String,
    pub words: Vec<Word>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Word {
    pub start: u64,
    pub end: u64,
    pub text: String,
}

impl Lyrics {
    /// Lyrics with these timed lines and plain text, found if there's anything in them.
    fn with(lines: Vec<LyricLine>, plain: Vec<String>) -> Self {
        let found = !lines.is_empty() || plain.iter().any(|s| !s.is_empty());
        Lyrics { found, lines, plain, ..Default::default() }
    }

    fn credited(mut self, links: &[(&str, &str)]) -> Self {
        self.credit = links.iter().map(|(name, url)| (name.to_string(), url.to_string())).collect();
        self
    }

    /// Whether there's a time for each word, not just each line.
    pub fn worded(&self) -> bool {
        self.lines.iter().any(|l| !l.main.words.is_empty())
    }

    /// Bring lyrics saved by a version that only knew line times into the current form.
    fn upgraded(mut self) -> Self {
        if self.lines.is_empty() && !self.synced.is_empty() {
            self.lines = formats::lrc::timed_lines(std::mem::take(&mut self.synced));
        }
        if self.credit.is_empty() && self.found {
            self = self.credited(lrclib::LINK);
        }
        self
    }

    /// How good these are for a song this long; higher is better.
    fn rank(&self, dur_ms: u64) -> Rank {
        if !self.found {
            return 0;
        }
        let Some(last) = self.lines.last() else {
            return if self.plain.iter().any(|s| !s.is_empty()) { 3 } else { 1 };
        };
        // Timed lyrics that stop early may be unfinished, or another version's, so whole ones go
        // first. But the song can also just have a long ending: unless they stop very early,
        // they're still better than plain text.
        let covers = |percent: u64| dur_ms == 0 || last.end.max(last.start) * 100 >= dur_ms * percent;
        match (covers(60), covers(25)) {
            (true, _) => 6 + self.worded() as Rank,
            (_, true) => 4 + self.worded() as Rank,
            _ => 2,
        }
    }
}

impl Lane {
    /// A lane from its timed words; their text, joined, is the line.
    fn of(mut words: Vec<Word>) -> Self {
        words.retain(|w| !w.text.is_empty());
        if let Some(w) = words.last_mut() {
            w.text.truncate(w.text.trim_end().len());
        }
        Lane { text: words.iter().map(|w| w.text.as_str()).collect(), words }
    }

    fn plain(text: &str) -> Self {
        Lane { text: text.trim().to_owned(), words: Vec::new() }
    }
}

#[cfg(test)]
impl Lane {
    /// The words with their times, to compare.
    fn timings(&self) -> Vec<(u64, u64, &str)> {
        self.words.iter().map(|w| (w.start, w.end, w.text.as_str())).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detail_and_length_decide() {
        let line = |start, worded: bool| LyricLine {
            start,
            end: start + 1000,
            main: if worded {
                Lane::of(vec![Word { start, end: start + 500, text: "a".into() }])
            } else {
                Lane::plain("a")
            },
            ..Default::default()
        };
        let words = Lyrics::with(vec![line(0, true), line(180_000, true)], Vec::new());
        let lines = Lyrics::with(vec![line(0, false), line(180_000, false)], Vec::new());
        let short = Lyrics::with(vec![line(0, true), line(30_000, true)], Vec::new());
        let half = Lyrics::with(vec![line(0, true), line(100_000, true)], Vec::new());
        let plain = Lyrics::with(Vec::new(), vec!["a".into()]);
        let order = [Lyrics::default(), short, plain, half, lines, words].map(|l| l.rank(200_000));
        assert!(order.is_sorted_by(|a, b| a < b), "{order:?}");
    }

    #[test]
    fn old_saved_lyrics_still_read() {
        let old = r#"{"uri":"u","found":true,"instrumental":false,"synced":[[1000,"Hi"],[3000,""]],"plain":["Hi"]}"#;
        let l = serde_json::from_str::<Lyrics>(old).unwrap().upgraded();
        assert_eq!((l.lines[0].start, l.lines[0].end, l.lookup), (1000, 3000, 0));
        assert_eq!(l.credit[0].0, "LRCLIB");
    }
}
