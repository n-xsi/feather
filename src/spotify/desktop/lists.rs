//! Lists of URIs: playlists, and the sections of Spotify's pages.

use super::{
    metadata::{TRACK, read_track},
    pictures::{hex, image_address, pick_picture, picture_url},
    services::Desktop,
};
use crate::{
    model::Track,
    spotify::{
        Collection, Kind,
        proto::{Msg, Out},
    },
};
use anyhow::{Context as _, Result, anyhow};
use std::collections::{HashMap, HashSet};

pub(super) const LISTS: &str = "/playlist/spotify.list.v1.ListReadService/GetLists";

/// List details asked for by number (the same numbers the answers use).
pub(super) mod attr {
    pub const URI: u32 = 1;
    pub const NAME: u32 = 3;
    pub const OWNER: u32 = 7;
    pub const PICTURE: u32 = 20;
    pub const PICTURES: u32 = 21;
}

#[derive(Clone, Debug, Default)]
pub(super) struct List {
    pub name: String,
    pub owner: String,
    /// (size name, address)
    pub pictures: Vec<(String, String)>,
    pub revision: String,
    pub items: Vec<String>,
}

impl Desktop {
    /// Lists (playlists, page sections) by URI, in the order asked; one that can't be read is
    /// `None`. `items` limits how many of each list's entries are sent.
    pub(super) async fn lists(&self, uris: &[String], items: Option<u32>) -> Result<Vec<Option<List>>> {
        let mut out: Vec<Option<List>> = Vec::new();
        for chunk in uris.chunks(50) {
            // Asking for the same list twice would fail the whole request.
            let mut seen = HashSet::new();
            let asked: Vec<&String> = chunk.iter().filter(|u| seen.insert(u.as_str())).collect();
            let body = asked.iter().fold(Out::default(), |o, u| o.msg(1, list_request(u, items)));
            let answer = self.call(LISTS, Some(body)).await?.unwrap_or_default();
            let got: HashMap<&str, Option<List>> =
                asked.iter().map(|u| u.as_str()).zip(Msg(&answer).msgs(1).map(read_list)).collect();
            out.extend(chunk.iter().map(|u| got.get(u.as_str()).cloned().flatten()));
        }
        Ok(out)
    }

    /// A page's sections: title and item URIs of each.
    pub(super) async fn page(&self, uri: &str) -> Result<Vec<(String, Vec<String>)>> {
        let page = self.lists(&[uri.to_owned()], None).await?.pop().flatten().unwrap_or_default();
        let sections: Vec<String> = page.items.into_iter().filter(|u| u.starts_with("spotify:section:")).collect();
        let lists = self.lists(&sections, None).await?;
        Ok(lists.into_iter().flatten().map(|l| (l.name, l.items)).collect())
    }

    /// A playlist with all its songs, for the ones the Web API won't show. `known` is a copy from
    /// before, returned as it is when nothing has changed.
    pub async fn playlist(&self, id: &str, known: Option<Collection>) -> Result<Collection> {
        let uri = format!("spotify:playlist:{id}");
        let list =
            self.lists(std::slice::from_ref(&uri), None).await?.pop().flatten().context("404: no such playlist")?;
        if let Some(k) = known.filter(|k| k.complete && !list.revision.is_empty() && k.snapshot == list.revision) {
            return Ok(k);
        }
        let songs: Vec<(u32, String)> =
            list.items.iter().filter(|u| u.starts_with("spotify:track:")).map(|u| (TRACK, u.clone())).collect();
        let mut seen = HashSet::new();
        let wanted: Vec<_> = songs.iter().filter(|s| seen.insert(s.1.clone())).cloned().collect();
        let details = self.metadata(&wanted).await?;
        let tracks: Vec<Track> = songs
            .iter()
            .filter_map(|s| Some(read_track(&s.1, Msg(details.get(s)?))))
            .filter(|t| !t.name.is_empty())
            .collect();
        if tracks.is_empty() && !songs.is_empty() {
            return Err(anyhow!("Spotify sent no songs for this playlist"));
        }
        Ok(Collection {
            key: format!("playlist:{id}"),
            kind: Some(Kind::Playlist),
            id: id.to_owned(),
            uri,
            snapshot: list.revision,
            title: list.name,
            owner: if list.owner == "spotify" { "Spotify".into() } else { list.owner },
            image: pick_picture(&list.pictures, &["large", "xlarge", "default", "small"]),
            total: tracks.len() as u32,
            tracks,
            complete: true,
            ..Default::default()
        })
    }
}

fn list_request(uri: &str, items: Option<u32>) -> Out {
    let attrs = |a: &[u32]| Out::default().packed(1, a);
    let entity = Out::default()
        .msg(1, attrs(&[attr::NAME, attr::OWNER, attr::PICTURE, attr::PICTURES]))
        .msg(2, Out::default().msg(2, attrs(&[attr::URI])));
    let fields = Out::default().msg(2, Out::default().msg(1, entity));
    let mut options = Out::default().msg(4, fields);
    if let Some(n) = items {
        options = options.msg(6, Out::default().int(1, n as u64));
    }
    Out::default().msg(1, Out::default().text(1, uri)).msg(2, options)
}

fn read_list(m: Msg) -> Option<List> {
    let info = m.msg(2).unwrap_or_default();
    if let Some(e) = info.msg(1) {
        log::info!("Spotify list: {}", e.text(6));
        return None;
    }
    let entity = m.msg(1)?;
    let a = entity.msg(attr::URI).unwrap_or_default();
    let mut pictures: Vec<(String, String)> = a
        .msg(attr::PICTURES)
        .map(|p| p.msgs(1).filter_map(|s| Some((s.text(1), picture_url(&s.text(2))?))).collect())
        .unwrap_or_default();
    if let Some(b) = a.bytes(attr::PICTURE).filter(|b| !b.is_empty() && pictures.is_empty()) {
        // Either the picture's id in binary or its address as text.
        let url = match std::str::from_utf8(b) {
            Ok(s) if s.starts_with("spotify:") => picture_url(s),
            _ if b.len() == 20 => Some(image_address(b)),
            _ => None,
        };
        pictures.extend(url.map(|u| ("default".to_owned(), u)));
    }
    Some(List {
        name: a.text(attr::NAME),
        owner: a.text(attr::OWNER),
        pictures,
        revision: info.bytes(7).map(hex).unwrap_or_default(),
        items: entity.msgs(2).filter_map(|i| i.msg(2)).map(|i| i.text(attr::URI)).filter(|u| !u.is_empty()).collect(),
    })
}
