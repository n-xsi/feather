pub mod lrc_red;
pub mod lrclib;
pub mod spotify;
pub mod unison;

use crate::model::Track;
use anyhow::Result;
use reqwest::{Client, StatusCode};
use serde_json::Value;
use std::{sync::OnceLock, time::Duration};

/// Link and email of whoever publishes this build, like "https://example.org; me@example.org".
/// lrc.red wants both in every request, so it's skipped while this is empty.
pub const CONTACT: &str = "";

/// In order of preference, if they're equally detailed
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

/// `None` if it doesn't have the song
async fn ask(url: &str, query: &[(&str, &str)]) -> Result<Option<Value>> {
    let query: Vec<_> = query.iter().filter(|(_, v)| !v.is_empty()).collect();
    let r = client().get(url).query(&query).send().await?;
    if r.status() == StatusCode::NOT_FOUND {
        return Ok(None);
    }
    Ok(Some(r.error_for_status()?.json().await?))
}

/// "Song - Remastered 2011" and "Song (feat. X)" to "Song"
fn plain_title(name: &str) -> String {
    let mut n = name;
    for cut in [" - ", " (feat", " (with", " [feat", " (Feat"] {
        if let Some(i) = n.find(cut) {
            n = &n[..i];
        }
    }
    n.trim().to_owned()
}

/// Lowercase letters and digits only, for comparing
fn fold(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Same title and at least one artist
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

fn seconds(t: &Track) -> String {
    (t.duration_ms / 1000).to_string()
}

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
    fn plain_titles() {
        assert_eq!(plain_title("Song - Remastered 2011"), "Song");
        assert_eq!(plain_title("Song (feat. X)"), "Song");
    }
}
