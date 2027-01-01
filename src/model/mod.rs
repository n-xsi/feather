//! Web API objects. Missing fields get defaults and broken list entries are skipped.

mod images;
mod pages;
mod seen;
mod text;

pub use images::{Image, pick_image};
pub use pages::{entry, list, page};
pub use seen::{Seen, SongKey, song_key};
pub use text::{capitalize, clean_html, fmt_ms, fmt_total, fold, plain_title};

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::collections::HashSet;

fn nd<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct ArtistRef {
    #[serde(default, deserialize_with = "nd")]
    pub id: String,
    #[serde(default, deserialize_with = "nd")]
    pub name: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Album {
    #[serde(default, deserialize_with = "nd")]
    pub id: String,
    #[serde(default, deserialize_with = "nd")]
    pub uri: String,
    #[serde(default, deserialize_with = "nd")]
    pub name: String,
    #[serde(default, deserialize_with = "nd")]
    pub album_type: String,
    #[serde(default, deserialize_with = "nd")]
    pub release_date: String,
    #[serde(default, deserialize_with = "nd")]
    pub images: Vec<Image>,
    #[serde(default, deserialize_with = "nd")]
    pub artists: Vec<ArtistRef>,
    #[serde(default, deserialize_with = "nd")]
    pub total_tracks: u32,
    #[serde(default, deserialize_with = "nd")]
    pub label: String,
    /// album, single, compilation or appears_on
    #[serde(default, deserialize_with = "nd")]
    pub album_group: String,
}

impl Album {
    pub fn year(&self) -> &str {
        self.release_date.get(..4).unwrap_or("")
    }
}

pub fn names(artists: &[ArtistRef]) -> String {
    artists.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", ")
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Track {
    #[serde(default, deserialize_with = "nd")]
    pub id: String,
    #[serde(default, deserialize_with = "nd")]
    pub uri: String,
    #[serde(default, deserialize_with = "nd")]
    pub name: String,
    #[serde(default, deserialize_with = "nd")]
    pub duration_ms: u64,
    #[serde(default, deserialize_with = "nd")]
    pub artists: Vec<ArtistRef>,
    #[serde(default)]
    pub album: Option<Album>,
    #[serde(default, deserialize_with = "nd")]
    pub explicit: bool,
    #[serde(default, deserialize_with = "nd")]
    pub is_local: bool,
    #[serde(default, rename = "type", deserialize_with = "nd")]
    pub kind: String,
}

impl Track {
    pub fn artist_line(&self) -> String {
        names(&self.artists)
    }
    pub fn album_name(&self) -> &str {
        self.album.as_ref().map_or("", |a| &a.name)
    }
    pub fn image(&self, min: u32) -> Option<String> {
        self.album.as_ref().and_then(|a| pick_image(&a.images, min))
    }
    pub fn playable(&self) -> bool {
        !self.uri.is_empty() && !self.is_local && (self.kind.is_empty() || self.kind == "track")
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Owner {
    #[serde(default, deserialize_with = "nd")]
    pub id: String,
    #[serde(default, deserialize_with = "nd")]
    pub display_name: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Total {
    #[serde(default, deserialize_with = "nd")]
    pub total: u32,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Playlist {
    #[serde(default, deserialize_with = "nd")]
    pub id: String,
    #[serde(default, deserialize_with = "nd")]
    pub uri: String,
    #[serde(default, deserialize_with = "nd")]
    pub name: String,
    #[serde(default, deserialize_with = "nd")]
    pub description: String,
    #[serde(default, deserialize_with = "nd")]
    pub images: Vec<Image>,
    #[serde(default, deserialize_with = "nd")]
    pub owner: Owner,
    #[serde(default, deserialize_with = "nd")]
    pub snapshot_id: String,
    #[serde(default, deserialize_with = "nd")]
    pub collaborative: bool,
    #[serde(default, alias = "items")]
    pub tracks: Option<Value>,
}

impl Playlist {
    pub fn total(&self) -> u32 {
        self.tracks.as_ref().and_then(|t| t.get("total")).and_then(|t| t.as_u64()).unwrap_or(0) as u32
    }
    pub fn editable_by(&self, user: &str) -> bool {
        self.collaborative || (!user.is_empty() && self.owner.id == user)
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Artist {
    #[serde(default, deserialize_with = "nd")]
    pub id: String,
    #[serde(default, deserialize_with = "nd")]
    pub uri: String,
    #[serde(default, deserialize_with = "nd")]
    pub name: String,
    #[serde(default, deserialize_with = "nd")]
    pub images: Vec<Image>,
    #[serde(default, deserialize_with = "nd")]
    pub genres: Vec<String>,
    #[serde(default, deserialize_with = "nd")]
    pub followers: Total,
}

impl From<&Artist> for ArtistRef {
    fn from(a: &Artist) -> Self {
        ArtistRef { id: a.id.clone(), name: a.name.clone() }
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Me {
    #[serde(default, deserialize_with = "nd")]
    pub id: String,
    #[serde(default, deserialize_with = "nd")]
    pub display_name: String,
    #[serde(default, deserialize_with = "nd")]
    pub images: Vec<Image>,
    #[serde(default, deserialize_with = "nd")]
    pub product: String,
    #[serde(default, deserialize_with = "nd")]
    pub country: String,
}

impl Me {
    pub fn name(&self) -> &str {
        if self.display_name.is_empty() { "Account" } else { &self.display_name }
    }

    pub fn plan(&self) -> String {
        if self.product.is_empty() { String::new() } else { format!("Spotify {}", capitalize(&self.product)) }
    }
}

/// Spotify has the single and the album version as separate songs.
pub fn dedupe_by_name(tracks: &mut Vec<Track>) {
    let mut seen = HashSet::new();
    tracks.retain(|t| seen.insert(t.name.to_lowercase()));
}
