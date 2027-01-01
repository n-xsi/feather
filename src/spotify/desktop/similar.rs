//! What Spotify's own apps play when the music ends

use super::services::Desktop;
use crate::{
    lineup::Seed,
    model::Track,
    spotify::proto::{Msg, Out},
};
use anyhow::Result;
use serde_json::Value;

pub(super) const AUTOPLAY: &str = "/context-resolve/v1/autoplay";
/// Makes a playlist out of a song
pub(super) const MIX: &str = "/inspiredby-mix/v2/seed_to_playlist";

/// Some are left out later.
const MAX: usize = 30;

impl Desktop {
    /// The most similar first
    pub async fn similar(&self, seed: &Seed) -> Result<Vec<Track>> {
        let Some(last) = seed.recent.last() else { return Ok(Vec::new()) };
        let new = |how: &str, found: Result<Vec<String>>| -> Vec<String> {
            let mut uris = found.unwrap_or_else(|e| {
                log::warn!("similar songs: {e:#}");
                Vec::new()
            });
            let total = uris.len();
            uris.retain(|u| u.starts_with("spotify:track:") && !seed.had.has_uri(u));
            log::info!("similar songs: {} of {total} are new, from {how}", uris.len());
            uris
        };
        let kind = seed.origin.split(':').nth(1).unwrap_or_default();
        let mut uris = new(&format!("autoplay for the {kind}"), self.autoplay(&seed.origin, &seed.recent).await);
        if uris.is_empty() && *last != seed.origin {
            uris = new("autoplay for the last song", self.autoplay(last, &seed.recent).await);
        }
        if uris.is_empty() {
            uris = new("a mix for the last song", self.mix(last).await);
        }
        uris.truncate(MAX);
        self.songs(&uris).await
    }

    /// `from` is a song, album, artist or playlist.
    async fn autoplay(&self, from: &str, recent: &[String]) -> Result<Vec<String>> {
        let body = recent.iter().fold(Out::default().text(1, from), |o, uri| o.text(2, uri));
        let answer = self.call_any(AUTOPLAY, Some(body)).await?.unwrap_or_default();
        Ok(songs_in(&answer))
    }

    async fn mix(&self, song: &str) -> Result<Vec<String>> {
        let path = format!("{MIX}/{song}?response-format=json");
        let answer = self.call_any(&path, None).await?.unwrap_or_default();
        let Some(list) = playlist_in(&String::from_utf8_lossy(&answer)) else { return Ok(Vec::new()) };
        Ok(self.lists(&[list], None).await?.pop().flatten().unwrap_or_default().items)
    }
}

/// It's JSON, but the same could come in protobuf.
pub(super) fn songs_in(answer: &[u8]) -> Vec<String> {
    let Ok(v) = serde_json::from_slice::<Value>(answer) else {
        return Msg(answer).msgs(5).flat_map(|page| page.msgs(4)).map(|t| t.text(1)).collect();
    };
    let pages = v["pages"].as_array().into_iter().flatten();
    let songs = pages.filter_map(|page| page["tracks"].as_array()).flatten();
    songs.filter_map(|t| t["uri"].as_str()).map(str::to_owned).collect()
}

fn playlist_in(text: &str) -> Option<String> {
    let start = &text[text.find("spotify:playlist:")?..];
    Some(start.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == ':').collect())
}
