use super::{Api, by_spotify, context_key};
use crate::{
    clock,
    config::{self, Private},
    history::leave_out_private,
    model::{self, Album, Artist, Playlist, Track},
    spotify::{Ev, Home, Shortcut},
};
use anyhow::Result;
use serde_json::Value;
use std::collections::HashSet;

/// Tops and saved albums don't change much.
const SLOW_SECS: u64 = 6 * 3600;
const RECENT_MAX: usize = 50;
const JUMP_MAX: usize = 8;

impl Api {
    /// What can't be loaded stays as it was.
    pub async fn home(&self, private: &Private) -> Result<()> {
        let mut home: Home = config::load_json("home").unwrap_or_default();
        let old = clock::now_secs().saturating_sub(home.slow_at) > SLOW_SECS;
        let recent = self.get("/me/player/recently-played?limit=50");
        let recent = if old { tokio::join!(recent, self.refresh_tops(&mut home)).0 } else { recent.await };
        if let Ok(mut v) = recent {
            let gaps = leave_out_private(&mut v, private);
            let mut recent = model::page::<Track>(&v, Some("track")).items;
            let mut jump = self.jump_back_in(&v, &home.jump).await;
            if gaps {
                // fill up with what was there before
                recent.append(&mut home.recent);
                jump.append(&mut home.jump);
            }
            (home.recent, home.jump) = (first(recent, RECENT_MAX, |t| &t.id), first(jump, JUMP_MAX, |s| &s.key));
        }
        config::save_json("home", &home);
        self.emit(Ev::Home(home));
        Ok(())
    }

    async fn refresh_tops(&self, home: &mut Home) {
        let (tracks, artists, albums, all_time) = tokio::join!(
            self.get("/me/top/tracks?limit=20&time_range=short_term"),
            self.get("/me/top/artists?limit=20&time_range=medium_term"),
            self.get("/me/albums?limit=20"),
            self.get("/me/top/tracks?limit=30&time_range=long_term"),
        );
        if tracks.is_ok() && artists.is_ok() {
            home.slow_at = clock::now_secs();
        }
        if let Ok(v) = tracks {
            home.top_tracks = model::page(&v, None).items;
        }
        if let Ok(v) = artists {
            home.top_artists = model::page(&v, None).items;
        }
        if let Ok(v) = albums {
            home.albums = model::page(&v, Some("album")).items;
        }
        if let Ok(v) = all_time {
            home.all_time = model::page(&v, None).items;
        }
    }

    /// `known` ones are from last time and aren't looked up again.
    async fn jump_back_in(&self, recent: &Value, known: &[Shortcut]) -> Vec<Shortcut> {
        let mut out: Vec<Shortcut> = Vec::new();
        for played in recent["items"].as_array().into_iter().flatten() {
            if out.len() >= JUMP_MAX {
                break;
            }
            let key = played["context"]["uri"].as_str().map(context_key).unwrap_or_default();
            if key.is_empty() || out.iter().any(|s| s.key == key) {
                continue;
            }
            match known.iter().find(|s| s.key == key) {
                Some(s) => out.push(s.clone()),
                None => out.extend(self.shortcut(&key, played).await),
            }
        }
        self.name_artists(&mut out).await;
        out.retain(|s| !s.title.is_empty());
        out
    }

    /// Artists have no name yet, see `name_artists`.
    async fn shortcut(&self, key: &str, played: &Value) -> Option<Shortcut> {
        let (kind, id) = key.split_once(':').unwrap_or((key, ""));
        let (title, subtitle, images) = match kind {
            "liked" => ("Liked Songs".into(), "Your library".into(), Vec::new()),
            "album" => {
                let al: Album = serde_json::from_value::<Track>(played["track"].clone()).ok()?.album?;
                let by = model::names(&al.artists);
                (al.name, by, al.images)
            }
            "playlist" => {
                let pl = self.playlist_info(id).await?;
                (pl.name, format!("Playlist by {}", pl.owner.display_name), pl.images)
            }
            "artist" => (String::new(), "Artist".into(), Vec::new()),
            _ => return None,
        };
        Some(Shortcut { key: key.to_owned(), title, subtitle, image: model::pick_image(&images, 120) })
    }

    /// Only the name, owner and pictures
    async fn playlist_info(&self, id: &str) -> Option<Playlist> {
        if by_spotify(id) {
            let id = [id.to_owned()];
            return self.ask_services("playlist", 8, self.desktop.playlists(&id)).await?.pop();
        }
        let url = format!("/playlists/{id}?fields=name,images,owner(display_name)");
        serde_json::from_value(self.get(&url).await.ok()?).ok()
    }

    async fn name_artists(&self, places: &mut [Shortcut]) {
        let nameless = places.iter().filter(|s| s.title.is_empty());
        let ids: Vec<&str> = nameless.filter_map(|s| s.key.strip_prefix("artist:")).collect();
        if ids.is_empty() {
            return;
        }
        let Ok(v) = self.get(&format!("/artists?ids={}", ids.join(","))).await else { return };
        for a in model::list::<Artist>(v.get("artists")) {
            if let Some(s) = places.iter_mut().find(|s| s.key == format!("artist:{}", a.id)) {
                s.image = model::pick_image(&a.images, 120);
                s.title = a.name;
            }
        }
    }
}

/// The first `n`, without repeats
fn first<T>(mut list: Vec<T>, n: usize, key: impl Fn(&T) -> &String) -> Vec<T> {
    let mut seen = HashSet::new();
    list.retain(|x| seen.insert(key(x).clone()));
    list.truncate(n);
    list
}
