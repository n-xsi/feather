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
    pub all_time: Vec<Track>,
    /// Recently played albums, playlists and artists
    pub jump: Vec<Shortcut>,
    /// When the tops and albums were fetched, in Unix seconds
    pub slow_at: u64,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LibraryMore {
    pub albums: Vec<Album>,
    pub artists: Vec<Artist>,
}

/// "album:ID", "playlist:ID", "artist:ID" or "liked"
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
    /// Only with the second sign-in
    pub extra: ArtistExtra,
}

impl ArtistPage {
    /// Without the ones they only appear on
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
    /// Waiting for someone to pick "Feather" in a Spotify app
    Unpaired,
    /// It has an account, but can't log in
    Offline,
    Ready,
    Failed(String),
}

#[derive(Clone, Default)]
pub struct EngineInfo {
    pub state: EngineState,
    pub version: String,
}
