//! lrc.red: often timed word by word. Only asked when `CONTACT` is filled in.

use super::{album_name, ask, client, first_artist, same_song, seconds};
use crate::{
    model::Track,
    spotify::lyrics::{Lyrics, formats::ttml},
};
use anyhow::Result;
use reqwest::StatusCode;
use serde_json::Value;

const URL: &str = "https://lrc.red/api/v1";

pub async fn find(t: &Track) -> Result<Lyrics> {
    let secs = seconds(t);
    let base = [("track", t.name.as_str()), ("artist", first_artist(t)), ("duration", secs.as_str())];
    let mut link = None;
    for album in [album_name(t), ""] {
        let v = ask(URL, &[&base[..], &[("album", album)]].concat()).await?.unwrap_or_default();
        link = pick(t, &v);
        if link.is_some() || album.is_empty() {
            break;
        }
    }
    let Some(link) = link else { return Ok(Lyrics::default()) };
    let r = client().get(link).send().await?;
    if r.status() == StatusCode::NOT_FOUND {
        return Ok(Lyrics::default());
    }
    let xml = r.error_for_status()?.text().await?;
    Ok(Lyrics::with(ttml::parse(&xml)?, Vec::new()).credited(&[("lrc.red", "https://lrc.red")]))
}

/// The address of the best of lrc.red's results: words before lines, then the closest length.
fn pick(t: &Track, v: &Value) -> Option<String> {
    let want = t.duration_ms as f64 / 1000.0;
    v["results"]
        .as_array()?
        .iter()
        .filter(|r| same_song(t, r["track_name"].as_str().unwrap_or(""), r["artist_name"].as_str().unwrap_or("")))
        .filter_map(|r| {
            let off = r["duration"].as_f64().map_or(0.0, |d| (d - want).abs());
            let link = r["lyricsUrl"].as_str().filter(|u| u.starts_with("https://lrc.red/"))?;
            let worded = matches!(r["timing_type"].as_str(), Some("word" | "syllable"));
            (off <= 10.0).then(|| (!worded, off, link.to_owned()))
        })
        .min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)))
        .map(|r| r.2)
}

#[cfg(test)]
mod tests {
    use super::{super::tests::song, *};
    use serde_json::json;

    #[test]
    fn lrc_red_prefers_words_then_length() {
        let t = song("Song", "Nova Lane", 200);
        let r = |kind: &str, dur: f64, url: &str| json!({"track_name": "Song", "artist_name": "Nova Lane", "duration": dur, "timing_type": kind, "lyricsUrl": url});
        let u = |n: u32| format!("https://lrc.red/l/{n}");
        let v = json!({"results": [r("line", 200.0, &u(1)), r("word", 204.0, &u(2)), r("word", 201.0, &u(3)), r("word", 260.0, &u(4))]});
        assert_eq!(pick(&t, &v), Some(u(3)));
        // Only ever followed to lrc.red itself.
        assert_eq!(pick(&t, &json!({"results": [r("word", 200.0, "https://example.org/l")]})), None);
    }
}
