//! LRCLIB's format for lyrics with word times.

use super::tidy;
use crate::spotify::lyrics::{Lane, LyricLine, Word};
use anyhow::{Result, anyhow};
use serde::Deserialize;

#[derive(Deserialize)]
struct File {
    #[serde(default)]
    lines: Vec<Line>,
}

#[derive(Deserialize)]
struct Line {
    #[serde(default)]
    text: String,
    start_ms: u64,
    end_ms: Option<u64>,
    words: Option<Vec<TimedWord>>,
}

#[derive(Deserialize)]
struct TimedWord {
    text: String,
    start_ms: u64,
    end_ms: Option<u64>,
}

pub fn parse(yaml: &str) -> Result<Vec<LyricLine>> {
    if yaml.trim().is_empty() {
        return Ok(Vec::new());
    }
    let file: File = serde_saphyr::from_str(yaml).map_err(|e| anyhow!("{e}"))?;
    let lines = file.lines.into_iter().map(|l| {
        let words = l.words.unwrap_or_default().into_iter();
        let words: Vec<Word> =
            words.map(|w| Word { start: w.start_ms, end: w.end_ms.unwrap_or(0), text: w.text }).collect();
        let main = if words.is_empty() { Lane::plain(&l.text) } else { Lane::of(words) };
        LyricLine { start: l.start_ms, end: l.end_ms.unwrap_or(0), main, ..Default::default() }
    });
    Ok(tidy(lines.collect()))
}
