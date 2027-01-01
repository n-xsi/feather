//! Asks several services at once and keeps the best: word times, then line times, then plain text.
//!
//! They get the title, artist, album and length, and Unison and Spotify the Spotify id. Nothing
//! else.

mod formats;
mod lookup;
mod services;

use serde::{Deserialize, Serialize};
use services::lrclib;

/// See `Lyrics::rank`
type Rank = u8;

/// `lines` if they're timed, else `plain`
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Lyrics {
    pub uri: String,
    pub found: bool,
    pub instrumental: bool,
    pub lines: Vec<LyricLine>,
    pub plain: Vec<String>,
    /// Names and links
    pub credit: Vec<(String, String)>,
    /// See `lookup::LOOKUP`
    pub lookup: u32,
    /// Some services didn't answer
    pub incomplete: bool,
    /// (start ms, line), only in files from before 0.5.3
    #[serde(skip_serializing)]
    pub synced: Vec<(u64, String)>,
}

/// Times are in ms.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LyricLine {
    pub start: u64,
    /// 0 if unknown
    pub end: u64,
    pub main: Lane,
    /// Backing vocals
    pub back: Option<Lane>,
    /// Sung by the second singer
    pub second: bool,
}

/// `words` is empty without word times. Joined, they give `text`.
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
    fn with(lines: Vec<LyricLine>, plain: Vec<String>) -> Self {
        let found = !lines.is_empty() || plain.iter().any(|s| !s.is_empty());
        Lyrics { found, lines, plain, ..Default::default() }
    }

    fn credited(mut self, links: &[(&str, &str)]) -> Self {
        self.credit = links.iter().map(|(name, url)| (name.to_string(), url.to_string())).collect();
        self
    }

    /// Has word times
    pub fn worded(&self) -> bool {
        self.lines.iter().any(|l| !l.main.words.is_empty())
    }

    /// From before 0.5.3
    fn upgraded(mut self) -> Self {
        if self.lines.is_empty() && !self.synced.is_empty() {
            self.lines = formats::lrc::timed_lines(std::mem::take(&mut self.synced));
        }
        if self.credit.is_empty() && self.found {
            self = self.credited(lrclib::LINK);
        }
        self
    }

    /// Higher is better.
    fn rank(&self, dur_ms: u64) -> Rank {
        if !self.found {
            return 0;
        }
        let Some(last) = self.lines.last() else {
            return if self.plain.iter().any(|s| !s.is_empty()) { 3 } else { 1 };
        };
        // timed lyrics that stop early may be unfinished or for another version, so complete ones
        // go first. But it can also be a long ending, so they still beat plain text unless they
        // stop very early
        let covers = |percent: u64| dur_ms == 0 || last.end.max(last.start) * 100 >= dur_ms * percent;
        match (covers(60), covers(25)) {
            (true, _) => 6 + self.worded() as Rank,
            (_, true) => 4 + self.worded() as Rank,
            _ => 2,
        }
    }
}

impl Lane {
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
    fn timings(&self) -> Vec<(u64, u64, &str)> {
        self.words.iter().map(|w| (w.start, w.end, w.text.as_str())).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_lyrics() {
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
    fn old_lyrics_format() {
        let old = r#"{"uri":"u","found":true,"instrumental":false,"synced":[[1000,"Hi"],[3000,""]],"plain":["Hi"]}"#;
        let l = serde_json::from_str::<Lyrics>(old).unwrap().upgraded();
        assert_eq!((l.lines[0].start, l.lines[0].end, l.lookup), (1000, 3000, 0));
        assert_eq!(l.credit[0].0, "LRCLIB");
    }
}
