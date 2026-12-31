//! The services lyrics come from, and what asking them has in common.

pub mod lrc_red;
pub mod lrclib;
pub mod spotify;
pub mod unison;

use crate::model::Track;
use anyhow::Result;
use reqwest::{Client, StatusCode};
use serde_json::Value;
use std::{sync::OnceLock, time::Duration};

/// A web link and an email address for whoever publishes this build of Feather, like
/// "https://example.org; me@example.org". lrc.red only wants requests that carry both, so it's
/// left out while this is empty.
pub const CONTACT: &str = "";

/// Services in the order they're preferred when their lyrics are equally detailed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    Unison,
    LrcRed,
    Spotify,
    Lrclib,
}

fn client() -> &'static Client {
    static CLIENT: OnceLock<Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        let contact = if CONTACT.is_empty() { String::new() } else { format!("; {CONTACT}") };
        Client::builder()
            .user_agent(format!("Feather/{} (desktop music player{contact})", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(6))
            .timeout(Duration::from_secs(12))
            .build()
            .unwrap_or_default()
    })
}

/// Ask for JSON; `None` when the service has nothing for this song.
async fn ask(url: &str, query: &[(&str, &str)]) -> Result<Option<Value>> {
    let query: Vec<_> = query.iter().filter(|(_, v)| !v.is_empty()).collect();
    let r = client().get(url).query(&query).send().await?;
    if r.status() == StatusCode::NOT_FOUND {
        return Ok(None);
    }
    Ok(Some(r.error_for_status()?.json().await?))
}

/// "Song - Remastered 2011" / "Song (feat. X)" -> "Song", for a looser second lookup.
fn plain_title(name: &str) -> String {
    let mut n = name;
    for cut in [" - ", " (feat", " (with", " [feat", " (Feat"] {
        if let Some(i) = n.find(cut) {
            n = &n[..i];
        }
    }
    n.trim().to_owned()
}

/// Letters and digits only, in lowercase, to compare titles and names.
fn fold(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Whether an answer is for this song: the same title and an artist in common.
fn same_song(t: &Track, title: &str, artist: &str) -> bool {
    let (a, b) = (fold(&plain_title(&t.name)), fold(&plain_title(title)));
    let titles = if a.is_empty() || b.is_empty() { t.name.trim() == title.trim() } else { a == b };
    let by = fold(artist);
    let shared = |x: String| by == x || (!x.is_empty() && !by.is_empty() && (by.contains(&x) || x.contains(&by)));
    titles && t.artists.iter().map(|x| fold(&x.name)).any(shared)
}

fn first_artist(t: &Track) -> &str {
    t.artists.first().map(|a| a.name.as_str()).unwrap_or("")
}

fn album_name(t: &Track) -> &str {
    t.album.as_ref().map(|a| a.name.as_str()).unwrap_or("")
}

/// The song's length in whole seconds, as the services want it.
fn seconds(t: &Track) -> String {
    (t.duration_ms / 1000).to_string()
}

/// Untimed lyrics, line by line.
fn plain_lines(text: &str) -> Vec<String> {
    text.lines().map(|s| s.trim().to_owned()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ArtistRef;

    pub fn song(name: &str, artist: &str, secs: u64) -> Track {
        Track {
            name: name.into(),
            duration_ms: secs * 1000,
            artists: vec![ArtistRef { id: String::new(), name: artist.into() }],
            ..Default::default()
        }
    }

    #[test]
    fn titles_lose_their_extras() {
        assert_eq!(plain_title("Song - Remastered 2011"), "Song");
        assert_eq!(plain_title("Song (feat. X)"), "Song");
    }
}
