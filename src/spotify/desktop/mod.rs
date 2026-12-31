//! What Spotify's own apps show but its public Web API doesn't offer: the home page's shelves,
//! playlists made by Spotify, artist banners and Spotify's lyrics.
//!
//! These come from the services Spotify's desktop app talks to, which only answer to a login made
//! with that app's client ID. That login is separate from the normal one, optional, and only made
//! when the user asks for it (Home or Settings). None of this is documented by Spotify, so every
//! answer is read leniently and the rest of Feather works without it.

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

/// Whether the extra login is there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DesktopState {
    #[default]
    Off,
    /// The browser is open on Spotify's login page.
    Waiting,
    On,
}

/// One titled row of Spotify's home page.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shelf {
    pub title: String,
    pub cards: Vec<Card>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Card {
    /// "playlist:ID", "album:ID", "artist:ID", "liked", or "track:ID" (then `track` is set).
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

/// What an artist page shows beyond the Web API's answer.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ArtistExtra {
    /// Wide picture across the top of their page.
    pub banner: Option<String>,
    pub followers: u64,
    pub monthly_listeners: u64,
}

impl Api {
    /// Tell the UI if Spotify ended the extra login.
    pub async fn check_desktop(&self) {
        if !self.desktop.connected().await {
            self.emit(Ev::Desktop(DesktopState::Off));
        }
    }
}
