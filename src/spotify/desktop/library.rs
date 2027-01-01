//! The user's playlists. The Web API leaves out the ones Spotify made.

use super::{
    lists::{List, owner},
    services::Desktop,
};
use crate::{
    model::{Image, Playlist},
    spotify::api::{uri_id, urlencode},
};
use anyhow::{Context as _, Result};
use std::collections::{HashMap, HashSet};

impl Desktop {
    /// `listed` and the playlists missing from it, in the library's order
    pub async fn library(&self, user: &str, listed: Vec<Playlist>) -> Result<Vec<Playlist>> {
        let uri = format!("spotify:user:{}:rootlist", urlencode(user));
        let root = self.lists(&[uri], None).await?.pop().flatten().context("the library can't be read")?;
        // the rest are folders
        let order: Vec<String> = root.items.iter().filter(|u| u.contains(":playlist:")).map(|u| uri_id(u)).collect();
        let known: HashSet<&str> = listed.iter().map(|p| p.id.as_str()).collect();
        let missing: Vec<String> = order.iter().filter(|id| !known.contains(id.as_str())).cloned().collect();
        let more = self.playlists(&missing).await?;
        Ok(merge(listed, more, &order))
    }

    /// Without the songs. Leaves out the ones that can't be read.
    pub async fn playlists(&self, ids: &[String]) -> Result<Vec<Playlist>> {
        let uris: Vec<String> = ids.iter().map(|id| format!("spotify:playlist:{id}")).collect();
        let lists = self.lists(&uris, Some(0)).await?;
        let found = ids.iter().zip(lists).filter_map(|(id, l)| Some(playlist(id, l?)));
        Ok(found.filter(|p| !p.name.is_empty()).collect())
    }
}

/// No `snapshot_id`, so opening one always asks for the newest songs.
fn playlist(id: &str, l: List) -> Playlist {
    let width = |size: &str| match size {
        "small" => 60,
        "default" => 300,
        "large" => 640,
        "xlarge" => 1000,
        _ => 0,
    };
    Playlist {
        id: id.to_owned(),
        uri: format!("spotify:playlist:{id}"),
        name: l.name,
        images: l.pictures.into_iter().map(|(size, url)| Image { width: width(&size), url }).collect(),
        owner: owner(l.owner),
        ..Default::default()
    }
}

/// Puts `more` where `order` has them.
pub fn merge(mut all: Vec<Playlist>, more: Vec<Playlist>, order: &[String]) -> Vec<Playlist> {
    let mut more: HashMap<String, Playlist> = more.into_iter().map(|p| (p.id.clone(), p)).collect();
    let mut at = 0;
    for id in order {
        if let Some(i) = all.iter().position(|p| p.id == *id) {
            at = at.max(i + 1);
        } else if let Some(p) = more.remove(id) {
            all.insert(at, p);
            at += 1;
        }
    }
    all
}
