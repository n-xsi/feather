//! Artist pages: who they are, their popular songs, their releases and every song on those.

use super::{Api, urlencode};
use crate::{
    config,
    model::{self, Album, Artist, Track},
    spotify::{ArtistExtra, ArtistPage, Ev},
};
use anyhow::{Result, anyhow};
use futures_util::future::join_all;
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};

const HOUR: Duration = Duration::from_secs(3600);
/// Releases listed at most.
const RELEASES_MAX: u64 = 200;

fn younger(key: &str, age: Duration) -> bool {
    config::json_age(key).is_some_and(|a| a < age)
}

impl Api {
    pub async fn artist(&self, id: &str) -> Result<()> {
        let key = format!("artist:{id}");
        let mut known = ArtistExtra::default();
        if let Some(page) = config::load_json::<ArtistPage>(&key) {
            known = page.extra.clone();
            if self.show_saved_artist(id, &key, page).await {
                return Ok(());
            }
        }
        let (u1, u2) = (format!("/artists/{id}"), format!("/artists/{id}/top-tracks?market=from_token"));
        let (artist, top, albums, extra) =
            tokio::join!(self.get(&u1), self.get(&u2), self.discography(id), self.artist_extra(id));
        let artist: Artist = serde_json::from_value(artist?).unwrap_or_default();
        let mut top = top.map(|v| model::list::<Track>(v.get("tracks"))).unwrap_or_default();
        if top.is_empty() && !artist.name.is_empty() {
            // GET /artists/{id}/top-tracks was removed in 2026; search by artist instead.
            top = self.songs_by(&artist).await;
        }
        model::dedupe_by_name(&mut top);
        // A banner that couldn't be loaded this time is kept from before.
        let extra = if extra == ArtistExtra::default() { known } else { extra };
        let page = ArtistPage { artist, top, albums, extra };
        config::save_json(&key, &page);
        self.emit(Ev::Artist(page));
        Ok(())
    }

    /// Show the page as it was the last time. True if that's recent enough to leave it at that.
    async fn show_saved_artist(&self, id: &str, key: &str, mut page: ArtistPage) -> bool {
        model::dedupe_by_name(&mut page.top);
        self.emit(Ev::Artist(page.clone()));
        // Pages saved before releases were grouped are refreshed straight away.
        let grouped = page.albums.iter().all(|al| !al.album_group.is_empty());
        if !grouped || !younger(key, 12 * HOUR) {
            return false;
        }
        // Saved before the extra sign-in was there: only what that adds is missing.
        if page.extra == ArtistExtra::default() {
            page.extra = self.artist_extra(id).await;
            if page.extra != ArtistExtra::default() {
                config::update_json(key, &page);
                self.emit(Ev::Artist(page));
            }
        }
        true
    }

    async fn songs_by(&self, artist: &Artist) -> Vec<Track> {
        let q = format!("artist:\"{}\"", artist.name);
        let Ok(v) = self.get(&format!("/search?type=track&limit=10&q={}", urlencode(&q))).await else {
            return Vec::new();
        };
        let mut songs = model::page::<Track>(&v["tracks"], None).items;
        songs.retain(|t| t.artists.iter().any(|a| a.id == artist.id));
        songs
    }

    /// An artist's banner and listener numbers, if the extra sign-in is there.
    async fn artist_extra(&self, id: &str) -> ArtistExtra {
        if !self.desktop.connected().await {
            return ArtistExtra::default();
        }
        // The page waits for this, so not for long.
        let extra = tokio::time::timeout(Duration::from_secs(6), self.desktop.artist(id)).await;
        self.check_desktop().await;
        extra.unwrap_or_else(|_| Err(anyhow!("no answer"))).unwrap_or_else(|e| {
            log::warn!("artist banner: {e:#}");
            ArtistExtra::default()
        })
    }

    /// All of an artist's releases (albums, singles, compilations, appearances), newest first
    /// within each group. Pages of 10, fetched together once the total is known.
    async fn discography(&self, id: &str) -> Vec<Album> {
        let url = |offset: u64| {
            format!("/artists/{id}/albums?include_groups=album,single,compilation,appears_on&limit=10&offset={offset}")
        };
        let Ok(first) = self.get(&url(0)).await else { return Vec::new() };
        let total = first["total"].as_u64().unwrap_or(0).min(RELEASES_MAX);
        let more = (10..total).step_by(10).map(|offset| async move { self.get(&url(offset)).await });
        let mut out = model::page::<Album>(&first, None).items;
        for v in join_all(more).await.into_iter().flatten() {
            out.extend(model::page::<Album>(&v, None).items);
        }
        let mut seen = HashSet::new();
        out.retain(|a| seen.insert(a.id.clone()));
        out
    }

    /// Every song the artist is credited on, from all their releases: newest release first,
    /// each song once.
    pub async fn artist_songs(&self, id: &str) -> Result<()> {
        let key = format!("artist-songs:{id}");
        if let Some(songs) = config::load_json::<Vec<Track>>(&key) {
            self.emit(Ev::ArtistSongs(id.to_owned(), songs));
            if younger(&key, 24 * HOUR) {
                return Ok(());
            }
        }
        let mut releases = match config::load_json::<ArtistPage>(&format!("artist:{id}")) {
            Some(p) if !p.albums.is_empty() => p.albums,
            _ => self.discography(id).await,
        };
        releases.sort_by(|a, b| b.release_date.cmp(&a.release_date));
        let full = self.full_albums(&releases).await;
        let mut seen = HashSet::new();
        let mut songs = Vec::new();
        for rel in &releases {
            let Some(album) = full.get(&rel.id) else { continue };
            for mut t in model::page::<Track>(&album["tracks"], None).items {
                // One copy of each song: the newest release's (deluxe and single versions repeat).
                if t.artists.iter().any(|a| a.id == id) && seen.insert(t.name.to_lowercase()) {
                    t.album = Some(rel.clone());
                    songs.push(t);
                }
            }
        }
        log::info!("artist songs: {} from {} releases", songs.len(), releases.len());
        config::save_json(&key, &songs);
        self.emit(Ev::ArtistSongs(id.to_owned(), songs));
        Ok(())
    }

    /// These albums with their songs, by id.
    async fn full_albums(&self, albums: &[Album]) -> HashMap<String, Value> {
        let ids: Vec<&str> = albums.iter().map(|a| a.id.as_str()).collect();
        let asked = ids.chunks(20).map(|some| {
            let url = format!("/albums?ids={}", some.join(","));
            async move { self.get(&url).await }
        });
        let mut out = HashMap::new();
        for v in join_all(asked).await.into_iter().flatten() {
            for al in v["albums"].as_array().into_iter().flatten() {
                if let Some(id) = al["id"].as_str() {
                    out.insert(id.to_owned(), al.clone());
                }
            }
        }
        out
    }
}
