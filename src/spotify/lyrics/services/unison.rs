//! Unison: lyrics added by the people who use Better Lyrics.

use super::{ask, first_artist, plain_lines, same_song, seconds};
use crate::{
    model::Track,
    spotify::{
        api::urlencode,
        lyrics::{
            Lyrics,
            formats::{lrc, ttml},
        },
    },
};
use anyhow::{Error, Result};
use reqwest::StatusCode;
use serde_json::Value;

const URL: &str = "https://unison.betterlyrics.org/lyrics";

pub async fn find(t: &Track) -> Result<Lyrics> {
    let secs = seconds(t);
    let id = if t.uri.starts_with("spotify:track:") { t.id.as_str() } else { "" };
    let by_name = [("song", t.name.as_str()), ("artist", first_artist(t)), ("duration", secs.as_str())];
    let asked = ask(URL, &[&by_name[..], &[("spotify", id)]].concat()).await;
    // It answers "unavailable" while it works out which song a Spotify id is.
    let linking = |e: &Error| {
        e.downcast_ref::<reqwest::Error>().and_then(|e| e.status()) == Some(StatusCode::SERVICE_UNAVAILABLE)
    };
    let v = match asked {
        Err(e) if !id.is_empty() && linking(&e) => ask(URL, &by_name).await?,
        r => r?,
    };
    Ok(v.map(|v| read(t, &v)).unwrap_or_default())
}

fn read(t: &Track, v: &Value) -> Lyrics {
    let d = &v["data"];
    let text = |k: &str| d[k].as_str().unwrap_or("");
    if !same_song(t, text("song"), text("artist")) {
        return Lyrics::default();
    }
    let body = text("lyrics");
    let l = match text("format") {
        "ttml" => Lyrics::with(ttml::parse(body).unwrap_or_default(), Vec::new()),
        "lrc" => Lyrics::with(lrc::timed_lines(lrc::parse(body)), Vec::new()),
        _ => Lyrics::with(Vec::new(), plain_lines(body)),
    };
    // Its licence asks for a link to the song there, and to who added the lyrics.
    let page = format!("https://unison.betterlyrics.org/song/{}", urlencode(text("videoId")));
    let mut credit = vec![("Unison".to_owned(), page)];
    let by = &d["submitter"];
    if let (Some(name), Some(key)) = (by["displayName"].as_str().filter(|n| !n.is_empty()), by["keyId"].as_str()) {
        credit.push((name.to_owned(), format!("https://unison.betterlyrics.org/curator/{}", urlencode(key))));
    }
    Lyrics { credit, ..l }
}

#[cfg(test)]
mod tests {
    use super::{super::tests::song, *};
    use serde_json::json;

    #[test]
    fn unison_answers_are_checked_and_credited() {
        let t = song("Night Drive (feat. Someone)", "Nova Lane", 200);
        let v = json!({"data": {"videoId": "ab c", "song": "Night drive", "artist": "Nova Lane & Friends",
            "format": "lrc", "lyrics": "[00:01.00]Hi\n[02:50.00]Bye",
            "submitter": {"keyId": "k1", "displayName": "Sam"}}});
        let l = read(&t, &v);
        assert_eq!(l.lines.len(), 2);
        assert_eq!(l.credit[0], ("Unison".into(), "https://unison.betterlyrics.org/song/ab%20c".into()));
        assert_eq!(l.credit[1], ("Sam".into(), "https://unison.betterlyrics.org/curator/k1".into()));
        assert!(!read(&song("Day Drive", "Nova Lane", 200), &v).found);
        assert!(!read(&song("Night Drive", "Iris Vale", 200), &v).found);
    }
}
