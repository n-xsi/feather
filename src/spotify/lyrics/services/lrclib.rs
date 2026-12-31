//! LRCLIB: open to everyone, and the largest.

use super::{album_name, ask, first_artist, plain_lines, plain_title, seconds};
use crate::{
    model::Track,
    spotify::lyrics::{
        Lyrics,
        formats::{lrc, lyricsfile},
    },
};
use anyhow::Result;
use serde_json::Value;

pub const LINK: &[(&str, &str)] = &[("LRCLIB", "https://lrclib.net")];

pub async fn find(t: &Track) -> Result<Lyrics> {
    let secs = seconds(t);
    let by = first_artist(t);
    let exact = ask(
        "https://lrclib.net/api/get",
        &[("track_name", &t.name), ("artist_name", by), ("album_name", album_name(t)), ("duration", &secs)],
    )
    .await?;
    let exact = exact.map(|v| read(&v)).unwrap_or_default();
    if exact.worded() {
        return Ok(exact);
    }
    // Looser search: plain title + artist. The same song is often there several times, and only
    // some of them have times for each word.
    let title = plain_title(&t.name);
    let results = match ask("https://lrclib.net/api/search", &[("track_name", &title), ("artist_name", by)]).await {
        Ok(v) => v.unwrap_or_default(),
        Err(e) if exact.found => {
            log::debug!("LRCLIB search: {e}");
            return Ok(exact);
        }
        Err(e) => return Err(e),
    };
    Ok(pick(t, &results).filter(|l| l.rank(t.duration_ms) > exact.rank(t.duration_ms)).unwrap_or(exact))
}

/// The best of LRCLIB's search results: the most detailed lyrics, then the closest length.
fn pick(t: &Track, results: &Value) -> Option<Lyrics> {
    let want = t.duration_ms as f64 / 1000.0;
    let off = |e: &Value| e["duration"].as_f64().map_or(f64::MAX, |d| (d - want).abs());
    let mut near: Vec<&Value> = results.as_array().into_iter().flatten().filter(|e| off(e) <= 4.0).collect();
    near.sort_by(|a, b| off(a).total_cmp(&off(b)));
    let mut best: Option<Lyrics> = None;
    for l in near.into_iter().map(read) {
        if best.as_ref().is_none_or(|b| l.rank(t.duration_ms) > b.rank(t.duration_ms)) {
            best = Some(l);
        }
    }
    best
}

fn read(v: &Value) -> Lyrics {
    let text = |k: &str| v[k].as_str().unwrap_or("");
    let timed = lrc::timed_lines(lrc::parse(text("syncedLyrics")));
    let mut lines = lyricsfile::parse(text("lyricsfile")).unwrap_or_else(|e| {
        log::info!("LRCLIB word times: {e}");
        Vec::new()
    });
    // Some word times were made for another recording: their lines start at other moments.
    if !timed.is_empty() && !lines.is_empty() {
        let mut off: Vec<u64> = lines.iter().zip(&timed).map(|(a, b)| a.start.abs_diff(b.start)).collect();
        off.sort_unstable();
        if off[off.len() / 2] > 1000 {
            lines.clear();
        }
    }
    if !timed.is_empty() && lines.iter().all(|l| l.main.words.is_empty()) {
        lines = timed;
    }
    let mut l = Lyrics::with(lines, plain_lines(text("plainLyrics"))).credited(LINK);
    l.instrumental = v["instrumental"].as_bool().unwrap_or(false);
    l.found |= l.instrumental;
    l
}

#[cfg(test)]
mod tests {
    use super::{super::tests::song, *};
    use serde_json::json;

    #[test]
    fn lrclib_word_times() {
        let v = json!({
            "syncedLyrics": "[00:13.14] Yeah\n[00:27.10] I've been tryna call",
            "plainLyrics": "Yeah\nI've been tryna call",
            "lyricsfile": "version: '1.0'\nlines:\n- text: Yeah\n  start_ms: 13140\n  end_ms: 14571\n  words:\n  - text: Yeah\n    start_ms: 13179\n- text: I've been tryna call\n  start_ms: 27100\n  end_ms: 28198\n  words:\n  - text: 'I''ve '\n    start_ms: 27139\n  - text: 'been '\n    start_ms: 27528\n  - text: 'tryna '\n    start_ms: 27819\n  - text: call\n    start_ms: 28130\n"
        });
        let l = read(&v);
        assert!(l.worded());
        assert_eq!(l.lines[1].main.text, "I've been tryna call");
        assert_eq!(l.lines[1].main.timings()[0], (27_139, 27_528, "I've "));
        assert_eq!(l.lines[1].main.timings()[3], (28_130, 28_198, "call"));
        // Word times from another recording are dropped for the line times.
        let mut off = v.clone();
        off["syncedLyrics"] = json!("[00:03.14] Yeah\n[00:17.10] I've been tryna call");
        let l = read(&off);
        assert!(!l.worded());
        assert_eq!(l.lines[0].start, 3140);
    }

    /// Asks LRCLIB for real: `cargo test --release live_lrclib -- --ignored --nocapture`
    #[test]
    #[ignore = "uses the network"]
    fn live_lrclib() {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let l = rt.block_on(find(&song("Blinding Lights", "The Weeknd", 200))).unwrap();
        println!("{} lines, words: {}", l.lines.len(), l.worded());
        assert!(l.worded() && l.lines.len() > 20);
    }
}
