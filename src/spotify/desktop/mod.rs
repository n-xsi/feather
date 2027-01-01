//! What the Web API doesn't have: Spotify's home page and own playlists, artist banners, lyrics.
//!
//! The desktop app gets these from its own services, which want a login with that app's client ID.
//! So it's a second sign-in, and only if the user wants it. None of it is documented. Everything is
//! read leniently, and the rest works without it.

mod cards;
mod lists;
mod metadata;
mod pictures;
mod services;
mod shelves;
#[cfg(test)]
mod tests;

pub use services::Desktop;

use super::{Ev, api::Api};
use crate::model::Track;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DesktopState {
    #[default]
    Off,
    Waiting,
    On,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shelf {
    pub title: String,
    pub cards: Vec<Card>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Card {
    /// "playlist:ID", "album:ID", "artist:ID", "liked", or "track:ID" with `track` set
    pub key: String,
    pub title: String,
    pub subtitle: String,
    pub image: Option<String>,
    pub track: Option<Track>,
}

impl PartialEq for Card {
    fn eq(&self, o: &Self) -> bool {
        (&self.key, &self.title, &self.subtitle, &self.image) == (&o.key, &o.title, &o.subtitle, &o.image)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ArtistExtra {
    pub banner: Option<String>,
    pub followers: u64,
    pub monthly_listeners: u64,
}

impl Api {
    /// Spotify may have ended the login.
    pub async fn check_desktop(&self) {
        if !self.desktop.connected().await {
            self.emit(Ev::Desktop(DesktopState::Off));
        }
    }
}
