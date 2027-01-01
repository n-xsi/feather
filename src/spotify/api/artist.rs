use super::{Api, urlencode};
use crate::{
    config,
    model::{self, Album, Artist, ArtistRef, Track},
    spotify::{ArtistExtra, ArtistPage, Ev},
};
use anyhow::{Error, Result, anyhow};
use futures_util::future::join_all;
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};

const HOUR: Duration = Duration::from_secs(3600);
const RELEASES_MAX: u64 = 200;

fn younger(key: &str, age: Duration) -> bool {
    config::json_age(key).is_some_and(|a| a < age)
}

impl Api {
    pub async fn artist(&self, id: &str) -> Result<()> {
        let key = format!("artist:{id}");
        let mut known = ArtistPage::default();
        if let Some(page) = config::load_json::<ArtistPage>(&key) {
            known = page.clone();
            if self.show_saved_artist(id, &key, page).await {
                return Ok(());
            }
        }
        let (u1, u2) = (format!("/artists/{id}"), format!("/artists/{id}/top-tracks?market=from_token"));
        let (artist, top, (mut albums, complete), extra) =
            tokio::join!(self.get(&u1), self.get(&u2), self.discography(id), self.artist_extra(id));
        let artist: Artist = serde_json::from_value(artist?).unwrap_or_default();
        let mut top = top.map(|v| model::list::<Track>(v.get("tracks"))).unwrap_or_default();
        if top.is_empty() && !artist.name.is_empty() {
            // GET /artists/{id}/top-tracks was removed in 2026
            top = self.songs_by(&ArtistRef::from(&artist)).await;
        }
        model::dedupe_by_name(&mut top);
        // if it failed, keep what we had
        let extra = if extra == ArtistExtra::default() { known.extra } else { extra };
        if !complete && albums.len() < known.albums.len() {
            albums = known.albums;
        }
        let page = ArtistPage { artist, top, albums, extra };
        // if some are missing, the next visit tries again
        if complete {
            config::save_json(&key, &page);
        }
        self.emit(Ev::Artist(page));
        Ok(())
    }

    /// True if it's recent enough to not load it again.
    async fn show_saved_artist(&self, id: &str, key: &str, mut page: ArtistPage) -> bool {
        model::dedupe_by_name(&mut page.top);
        self.emit(Ev::Artist(page.clone()));
        // saved before releases had groups
        let grouped = page.albums.iter().all(|al| !al.album_group.is_empty());
        if !grouped || !younger(key, 12 * HOUR) {
            return false;
        }
        // saved before the second sign-in, only that part is missing
        if page.extra == ArtistExtra::default() {
            page.extra = self.artist_extra(id).await;
            if page.extra != ArtistExtra::default() {
                config::update_json(key, &page);
                self.emit(Ev::Artist(page));
            }
        }
        true
    }

    pub async fn songs_by(&self, artist: &ArtistRef) -> Vec<Track> {
        let q = format!("artist:\"{}\"", artist.name);
        let Ok(v) = self.get(&format!("/search?type=track&limit=10&q={}", urlencode(&q))).await else {
            return Vec::new();
        };
        let mut songs = model::page::<Track>(&v["tracks"], None).items;
        songs.retain(|t| t.artists.iter().any(|a| a.id == artist.id));
        songs
    }

    async fn artist_extra(&self, id: &str) -> ArtistExtra {
        if !self.desktop.connected().await {
            return ArtistExtra::default();
        }
        // the page waits for this
        let extra = tokio::time::timeout(Duration::from_secs(6), self.desktop.artist(id)).await;
        self.check_desktop().await;
        extra.unwrap_or_else(|_| Err(anyhow!("no answer"))).unwrap_or_else(|e| {
            log::warn!("artist banner: {e:#}");
            ArtistExtra::default()
        })
    }

    /// Newest first in each group, and whether that's all of them. Pages of 10, loaded at once when
    /// the total is known.
    async fn discography(&self, id: &str) -> (Vec<Album>, bool) {
        let url = |offset: u64| {
            format!("/artists/{id}/albums?include_groups=album,single,compilation,appears_on&limit=10&offset={offset}")
        };
        let Ok(first) = self.get(&url(0)).await else { return (Vec::new(), false) };
        let total = first["total"].as_u64().unwrap_or(0).min(RELEASES_MAX);
        let more = (10..total).step_by(10).map(|offset| async move { self.get(&url(offset)).await });
        let more = join_all(more).await;
        let complete = more.iter().all(Result::is_ok);
        let mut out = model::page::<Album>(&first, None).items;
        for v in more.into_iter().flatten() {
            out.extend(model::page::<Album>(&v, None).items);
        }
        let mut seen = HashSet::new();
        out.retain(|a| seen.insert(a.id.clone()));
        (out, complete)
    }

    /// Newest release first, each song once.
    pub async fn artist_songs(&self, id: &str) -> Result<()> {
        let key = format!("artist-songs:{id}");
        let known = config::load_json::<Vec<Track>>(&key).unwrap_or_default();
        let had = known.len();
        // up to 0.7.2 a failed load was saved as an empty list
        if had > 0 {
            self.emit(Ev::ArtistSongs(id.to_owned(), known));
            if younger(&key, 24 * HOUR) {
                return Ok(());
            }
        }
        let (mut releases, complete) = match config::load_json::<ArtistPage>(&format!("artist:{id}")) {
            Some(p) if !p.albums.is_empty() => (p.albums, true),
            _ => self.discography(id).await,
        };
        releases.sort_by(|a, b| b.release_date.cmp(&a.release_date));
        let (full, failed) = self.full_albums(&releases).await;
        let mut seen = HashSet::new();
        let mut songs = Vec::new();
        for rel in &releases {
            let Some(album) = full.get(&rel.id) else { continue };
            for mut t in model::page::<Track>(&album["tracks"], None).items {
                // deluxe and single versions repeat songs
                if t.artists.iter().any(|a| a.id == id) && seen.insert(t.name.to_lowercase()) {
                    t.album = Some(rel.clone());
                    songs.push(t);
                }
            }
        }
        log::info!("artist songs: {} from {} releases", songs.len(), releases.len());
        let failed = failed.or_else(|| (!complete).then(|| anyhow!("Some releases didn't load.")));
        if let Some(e) = failed {
            if songs.len() > had {
                self.emit(Ev::ArtistSongs(id.to_owned(), songs));
            }
            return Err(e);
        }
        config::save_json(&key, &songs);
        self.emit(Ev::ArtistSongs(id.to_owned(), songs));
        Ok(())
    }

    /// By id, and the error if some didn't load.
    async fn full_albums(&self, albums: &[Album]) -> (HashMap<String, Value>, Option<Error>) {
        let ids: Vec<&str> = albums.iter().map(|a| a.id.as_str()).collect();
        let asked = ids.chunks(20).map(|some| {
            let url = format!("/albums?ids={}", some.join(","));
            async move { self.get(&url).await }
        });
        let (mut out, mut failed) = (HashMap::new(), None);
        for v in join_all(asked).await {
            match v {
                Ok(v) => {
                    for al in v["albums"].as_array().into_iter().flatten() {
                        if let Some(id) = al["id"].as_str() {
                            out.insert(id.to_owned(), al.clone());
                        }
                    }
                }
                Err(e) => failed = Some(e),
            }
        }
        (out, failed)
    }
}
