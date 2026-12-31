//! Lists of songs: Liked Songs, playlists and albums.

use super::Api;
use crate::{
    config,
    model::{self, Album, Playlist, Track},
    spotify::{Collection, Ev, Kind},
};
use anyhow::{Result, anyhow};
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::Mutex as AsyncMutex;

impl Api {
    /// Fetch remaining pages into `coll`. Streams them to the UI unless `quiet`
    /// (used when a cached copy is already on screen, to avoid the list shrinking and regrowing).
    async fn fill(
        &self,
        coll: &mut Collection,
        next: Option<String>,
        wrap: Option<&str>,
        quiet: bool,
        album: Option<&Album>,
    ) -> Result<()> {
        if !quiet {
            self.emit(Ev::Collection(coll.clone()));
        }
        if let Some(n) = next {
            let key = coll.key.clone();
            let mut acc = Vec::new();
            self.pages::<Track>(n, wrap, 20_000, |mut items, done| {
                if let Some(al) = album {
                    for t in &mut items {
                        t.album.get_or_insert_with(|| al.clone());
                    }
                }
                acc.extend(items.iter().cloned());
                if !quiet {
                    self.emit(Ev::CollectionMore { key: key.clone(), tracks: items, complete: done });
                }
            })
            .await?;
            coll.tracks.extend(acc);
        }
        coll.complete = true;
        if quiet {
            self.emit(Ev::Collection(coll.clone()));
        }
        config::save_json(&coll.key, coll);
        Ok(())
    }

    pub async fn liked(&self) -> Result<()> {
        let key = "liked".to_string();
        let cached: Option<Collection> = config::load_json(&key);
        if let Some(c) = &cached {
            self.emit(Ev::Collection(c.clone()));
        }
        let v = self.get("/me/tracks?limit=50").await?;
        let p = model::page::<Track>(&v, Some("track"));
        if let Some(c) = &cached {
            let same = c.complete
                && c.total == p.total
                && c.tracks.iter().take(p.items.len()).map(|t| &t.id).eq(p.items.iter().map(|t| &t.id));
            if same {
                return Ok(());
            }
        }
        let mut coll = Collection {
            key,
            kind: Some(Kind::Liked),
            title: "Liked Songs".into(),
            total: p.total,
            tracks: p.items,
            complete: p.next.is_none(),
            ..Default::default()
        };
        self.fill(&mut coll, p.next, Some("track"), cached.is_some(), None).await
    }

    pub async fn playlist(&self, id: &str, known_snapshot: Option<String>) -> Result<()> {
        let key = format!("playlist:{id}");
        let cached: Option<Collection> = config::load_json(&key);
        if let Some(c) = &cached {
            self.emit(Ev::Collection(c.clone()));
            if c.complete && !c.snapshot.is_empty() && known_snapshot.as_deref() == Some(c.snapshot.as_str()) {
                return Ok(());
            }
        }
        let lock = self.playlist_lock(id);
        let _held = lock.lock().await;
        self.load_playlist(id).await.map(|_| ())
    }

    pub fn playlist_lock(&self, id: &str) -> Arc<AsyncMutex<()>> {
        self.playlist_locks.lock().unwrap().entry(id.to_owned()).or_default().clone()
    }

    /// A playlist as it is on Spotify now: the cached copy if nothing changed, else loaded again
    /// (and sent to the UI). Call with its `playlist_lock` held.
    pub async fn load_playlist(&self, id: &str) -> Result<Collection> {
        let key = format!("playlist:{id}");
        let cached: Option<Collection> = config::load_json(&key);
        // The Web API doesn't show playlists made by Spotify (their ids all start the same).
        let theirs = id.starts_with("37i9dQZ");
        let connected = self.desktop.connected().await;
        if theirs && connected {
            return self.load_from_services(id, cached).await;
        }
        let v = match self.get(&format!("/playlists/{id}")).await {
            Ok(v) => v,
            Err(e) if connected && e.to_string().starts_with("404") => {
                return self.load_from_services(id, cached).await;
            }
            Err(_) if theirs => {
                return Err(anyhow!(
                    "Spotify made this playlist. Connect it under Settings > Account to open it here."
                ));
            }
            Err(e) => return Err(e),
        };
        let pl: Playlist = serde_json::from_value(v.clone()).unwrap_or_default();
        let quiet = cached.is_some();
        if let Some(c) = cached.filter(|c| c.complete && !pl.snapshot_id.is_empty() && c.snapshot == pl.snapshot_id) {
            return Ok(c);
        }
        let songs = v.get("tracks").or_else(|| v.get("items")).unwrap_or(&Value::Null);
        let page = model::page::<Track>(songs, Some("track"));
        let mut coll = Collection {
            key,
            kind: Some(Kind::Playlist),
            id: id.to_owned(),
            total: page.total.max(pl.total()),
            uri: pl.uri,
            snapshot: pl.snapshot_id,
            title: pl.name,
            description: model::clean_html(&pl.description),
            owner: pl.owner.display_name,
            image: model::pick_image(&pl.images, 300),
            tracks: page.items,
            complete: page.next.is_none(),
            ..Default::default()
        };
        self.fill(&mut coll, page.next, Some("track"), quiet, None).await?;
        Ok(coll)
    }

    /// The same from Spotify's own services, for playlists the Web API won't show.
    async fn load_from_services(&self, id: &str, cached: Option<Collection>) -> Result<Collection> {
        let coll = self.desktop.playlist(id, cached).await;
        self.check_desktop().await;
        let coll = coll?;
        config::save_json(&coll.key, &coll);
        self.emit(Ev::Collection(coll.clone()));
        Ok(coll)
    }

    pub async fn album(&self, id: &str) -> Result<()> {
        let key = format!("album:{id}");
        if let Some(c) = config::load_json::<Collection>(&key).filter(|c| c.complete) {
            // Albums don't change; the cached copy is final.
            self.emit(Ev::Collection(c));
            return Ok(());
        }
        let v = self.get(&format!("/albums/{id}")).await?;
        let mut al: Album = serde_json::from_value(v.clone()).unwrap_or_default();
        let p = model::page::<Track>(v.get("tracks").unwrap_or(&Value::Null), None);
        al.artists.truncate(4);
        let mut tracks = p.items;
        for t in &mut tracks {
            t.album.get_or_insert_with(|| al.clone());
        }
        let mut coll = Collection {
            key,
            kind: Some(Kind::Album),
            id: id.to_owned(),
            uri: al.uri.clone(),
            title: al.name.clone(),
            artists: al.artists.clone(),
            year: al.year().to_owned(),
            image: model::pick_image(&al.images, 300),
            total: p.total.max(al.total_tracks),
            tracks,
            complete: p.next.is_none(),
            ..Default::default()
        };
        self.fill(&mut coll, p.next, None, false, Some(&al)).await
    }
}
