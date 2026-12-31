//! What the pages show, as the backend sends it and keeps it on disk.

use super::ArtistExtra;
use crate::model::{Album, Artist, ArtistRef, Playlist, Track};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Playlist,
    Album,
    Liked,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Collection {
    pub key: String,
    pub kind: Option<Kind>,
    pub id: String,
    pub uri: String,
    pub snapshot: String,
    pub title: String,
    pub description: String,
    pub owner: String,
    pub artists: Vec<ArtistRef>,
    pub year: String,
    pub image: Option<String>,
    pub tracks: Vec<Track>,
    pub total: u32,
    pub complete: bool,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub recent: Vec<Track>,
    pub top_tracks: Vec<Track>,
    pub top_artists: Vec<Artist>,
    pub albums: Vec<Album>,
    /// Top tracks over all time.
    pub all_time: Vec<Track>,
    /// Albums, playlists and artists played lately, newest first.
    pub jump: Vec<Shortcut>,
    /// Unix seconds when the slow-changing parts (tops, albums) were fetched.
    pub slow_at: u64,
}

/// The rest of the library beside playlists.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LibraryMore {
    pub albums: Vec<Album>,
    pub artists: Vec<Artist>,
}

/// A place to jump back into: "album:ID", "playlist:ID", "artist:ID" or "liked".
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Shortcut {
    pub key: String,
    pub title: String,
    pub subtitle: String,
    pub image: Option<String>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ArtistPage {
    pub artist: Artist,
    pub top: Vec<Track>,
    pub albums: Vec<Album>,
    /// Only with the extra Spotify sign-in.
    pub extra: ArtistExtra,
}

impl ArtistPage {
    /// Their own releases, without those they only appear on.
    pub fn own_releases(&self) -> impl Iterator<Item = &Album> {
        self.albums.iter().filter(|al| al.album_group != "appears_on")
    }
}

#[derive(Clone, Default)]
pub struct SearchResults {
    pub query: String,
    pub tracks: Vec<Track>,
    pub artists: Vec<Artist>,
    pub albums: Vec<Album>,
    pub playlists: Vec<Playlist>,
}

impl SearchResults {
    /// Nothing was found.
    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty() && self.artists.is_empty() && self.albums.is_empty() && self.playlists.is_empty()
    }
}

#[derive(Clone, Copy, Default)]
pub struct CacheSizes {
    pub audio: u64,
    pub images: u64,
    pub data: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum EngineState {
    #[default]
    Off,
    NeedKey,
    Downloading,
    Starting,
    /// Running, waiting for the user to pick "Feather" in a Spotify app.
    Unpaired,
    Ready,
    Failed(String),
}

#[derive(Clone, Default)]
pub struct EngineInfo {
    pub state: EngineState,
    pub version: String,
}
