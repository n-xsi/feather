use super::{Api, by_spotify, urlencode};
use crate::{
    config,
    model::{self, Artist, Me, Playlist, Track},
    spotify::{Ev, LibraryMore, SearchResults, desktop},
};
use anyhow::{Result, ensure};
use reqwest::Method;
use serde_json::Value;
use std::time::Instant;

/// Ids per request
pub const CHECK_MAX: usize = 40;

impl Api {
    pub async fn me(&self) -> Result<()> {
        let me: Me = serde_json::from_value(self.get("/me").await?)?;
        if !me.product.is_empty() && me.product != "premium" {
            self.emit(Ev::Toast("Streaming needs Spotify Premium. Browsing still works.".into()));
        }
        *self.me_id.lock().unwrap() = me.id.clone();
        config::save_json("me", &me);
        self.emit(Ev::Ready(me));
        Ok(())
    }

    pub async fn library(&self) -> Result<()> {
        self.my_playlists().await?;
        // keep the cached part if one fails
        let mut more: LibraryMore = config::load_json("library-more").unwrap_or_default();
        let mut albums = Vec::new();
        if self.pages("/me/albums?limit=50".into(), Some("album"), 1000, |page, _| albums.extend(page)).await.is_ok() {
            more.albums = albums;
        }
        match self.followed_artists().await {
            Ok(artists) => more.artists = artists,
            Err(e) => log::warn!("followed artists: {e}"),
        }
        config::save_json("library-more", &more);
        self.emit(Ev::LibraryMore(more));
        Ok(())
    }

    pub async fn my_playlists(&self) -> Result<()> {
        let mut all = Vec::new();
        self.pages::<Playlist>("/me/playlists?limit=50".into(), None, 5000, |items, _| all.extend(items)).await?;
        if self.desktop.connected().await {
            all = self.add_spotifys(all).await;
        }
        config::save_json("library", &all);
        self.emit(Ev::Library(all));
        Ok(())
    }

    /// The playlists by Spotify are missing from `listed`.
    async fn add_spotifys(&self, listed: Vec<Playlist>) -> Vec<Playlist> {
        let whole = async { self.desktop.library(&self.user().await?, listed.clone()).await };
        if let Some(all) = self.ask_services("library", 8, whole).await {
            log::info!(
                "library: {} playlists, {} of them from Spotify's services",
                all.len(),
                all.len() - listed.len()
            );
            return all;
        }
        // the ones from last time
        let last: Vec<Playlist> = config::load_json("library").unwrap_or_default();
        let order: Vec<String> = last.iter().map(|p| p.id.clone()).collect();
        desktop::merge(listed, last.into_iter().filter(|p| by_spotify(&p.id)).collect(), &order)
    }

    async fn user(&self) -> Result<String> {
        let known = self.me_id.lock().unwrap().clone();
        if !known.is_empty() {
            return Ok(known);
        }
        Ok(serde_json::from_value::<Me>(self.get("/me").await?)?.id)
    }

    async fn followed_artists(&self) -> Result<Vec<Artist>> {
        let mut url = "/me/following?type=artist&limit=50".to_owned();
        let mut all = Vec::new();
        for _ in 0..20 {
            let v = self.get(&url).await?;
            let page = model::page::<Artist>(&v["artists"], None);
            all.extend(page.items);
            match page.next {
                Some(next) => url = next,
                None => break,
            }
        }
        Ok(all)
    }

    pub async fn search(&self, q: &str) -> Result<()> {
        let url = format!("/search?type=track,artist,album,playlist&limit=10&q={}", urlencode(q));
        let playlists = self.ask_services("search", 3, self.desktop.find_playlists(q));
        let (v, playlists) = tokio::join!(self.get(&url), playlists);
        let v = v?;
        let sec = |k: &str| v.get(k).cloned().unwrap_or(Value::Null);
        let playlists = playlists.filter(|p| !p.is_empty());
        self.emit(Ev::Search(SearchResults {
            query: q.to_owned(),
            tracks: model::page(&sec("tracks"), None).items,
            artists: model::page(&sec("artists"), None).items,
            albums: model::page(&sec("albums"), None).items,
            playlists: playlists.unwrap_or_else(|| model::page(&sec("playlists"), None).items),
        }));
        Ok(())
    }

    pub async fn track(&self, id: &str) -> Result<Track> {
        Ok(serde_json::from_value(self.get(&format!("/tracks/{id}")).await?)?)
    }

    pub async fn check_saved(&self, ids: Vec<String>) -> Result<()> {
        let at = Instant::now();
        let uris: Vec<String> = ids.iter().map(|id| urlencode(&format!("spotify:track:{id}"))).collect();
        let v = self.get(&format!("/me/library/contains?uris={}", uris.join(","))).await?;
        let saved: Vec<bool> = serde_json::from_value(v)?;
        ensure!(saved.len() == ids.len(), "asked about {} songs, heard of {}", ids.len(), saved.len());
        self.emit(Ev::AreSaved { at, songs: ids.into_iter().zip(saved).collect() });
        Ok(())
    }

    /// If it fails, the UI gets the old state back.
    pub async fn set_saved(&self, id: &str, save: bool) -> Result<()> {
        let method = if save { Method::PUT } else { Method::DELETE };
        let url = format!("/me/library?uris={}", urlencode(&format!("spotify:track:{id}")));
        if let Err(e) = self.request(method, &url, None).await {
            self.emit(Ev::AreSaved { at: Instant::now(), songs: vec![(id.to_owned(), !save)] });
            return Err(e);
        }
        self.emit(Ev::Saved(id.to_owned(), save));
        self.toast(if save { "Added to Liked Songs" } else { "Removed from Liked Songs" });
        Ok(())
    }
}
