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
    // looser, just title and artist. Songs are often there several times and only some have word
    // times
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

/// The most detailed, then the closest length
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
    // word times can be from another recording, then the lines start at other times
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
            "syncedLyrics": "[00:13.14] Okay\n[00:27.10] It's four words long",
            "plainLyrics": "Okay\nIt's four words long",
            "lyricsfile": "version: '1.0'\nlines:\n- text: Okay\n  start_ms: 13140\n  end_ms: 14571\n  words:\n  - text: Okay\n    start_ms: 13179\n- text: It's four words long\n  start_ms: 27100\n  end_ms: 28198\n  words:\n  - text: 'It''s '\n    start_ms: 27139\n  - text: 'four '\n    start_ms: 27528\n  - text: 'words '\n    start_ms: 27819\n  - text: long\n    start_ms: 28130\n"
        });
        let l = read(&v);
        assert!(l.worded());
        assert_eq!(l.lines[1].main.text, "It's four words long");
        assert_eq!(l.lines[1].main.timings()[0], (27_139, 27_528, "It's "));
        assert_eq!(l.lines[1].main.timings()[3], (28_130, 28_198, "long"));
        // word times from another recording
        let mut off = v.clone();
        off["syncedLyrics"] = json!("[00:03.14] Okay\n[00:17.10] It's four words long");
        let l = read(&off);
        assert!(!l.worded());
        assert_eq!(l.lines[0].start, 3140);
    }

    /// Asks the real LRCLIB: `cargo test --release live_lrclib -- --ignored --nocapture`
    #[test]
    #[ignore = "uses the network"]
    fn live_lrclib() {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let l = rt.block_on(find(&song("Blinding Lights", "The Weeknd", 200))).unwrap();
        println!("{} lines, words: {}", l.lines.len(), l.worded());
        assert!(l.worded() && l.lines.len() > 20);
    }
}
