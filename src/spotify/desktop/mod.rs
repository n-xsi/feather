//! What the Web API doesn't have: Spotify's home page and own playlists, artist banners, lyrics,
//! similar songs.
//!
//! The desktop app gets these from its own services, which want a login with that app's client ID.
//! So it's a second sign-in, and only if the user wants it. None of it is documented. Everything is
//! read leniently, and the rest works without it.

mod cards;
mod library;
mod lists;
mod metadata;
mod pictures;
mod search;
mod services;
mod shelves;
mod similar;
#[cfg(test)]
mod tests;

pub use library::merge;
pub use services::Desktop;

use super::{Ev, api::Api};
use crate::model::Track;
use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::time::timeout;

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

    /// For things that also work without the services. `None` if they aren't connected, fail or
    /// take too long.
    pub async fn ask_services<T>(&self, what: &str, secs: u64, ask: impl Future<Output = Result<T>>) -> Option<T> {
        let asked = async {
            if !self.desktop.connected().await {
                return Ok(None);
            }
            ask.await.map(Some)
        };
        match timeout(Duration::from_secs(secs), asked).await.unwrap_or_else(|_| Err(anyhow!("took too long"))) {
            Ok(got) => got,
            Err(e) => {
                log::warn!("{what} from Spotify's services: {e:#}");
                self.check_desktop().await;
                None
            }
        }
    }
}
