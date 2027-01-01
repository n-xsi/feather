use super::{
    ArtistExtra,
    pictures::{images, picture_url},
    services::Desktop,
};
use crate::{
    model::{Album, ArtistRef, Track},
    spotify::{
        api::uri_id,
        proto::{Msg, Out},
    },
};
use anyhow::Result;
use std::collections::{HashMap, HashSet};

pub(super) const METADATA: &str = "/extended-metadata/v0/extended-metadata";

pub(super) const ARTIST: u32 = 8;
pub(super) const ALBUM: u32 = 9;
pub(super) const TRACK: u32 = 10;
pub(super) const VISUAL_IDENTITY: u32 = 179;
pub(super) const REPUTATION: u32 = 185;
const BATCH: usize = 400;

impl Desktop {
    /// By (kind, URI)
    pub(super) async fn metadata(&self, wanted: &[(u32, String)]) -> Result<HashMap<(u32, String), Vec<u8>>> {
        let mut out = HashMap::new();
        for chunk in wanted.chunks(BATCH) {
            let body = chunk.iter().fold(Out::default(), |o, (kind, uri)| {
                o.msg(2, Out::default().text(1, uri).msg(2, Out::default().int(1, *kind as u64)))
            });
            let answer = self.call(METADATA, Some(body)).await?.unwrap_or_default();
            for group in Msg(&answer).msgs(2) {
                let kind = group.int(2) as u32;
                for e in group.msgs(3) {
                    if let Some(v) = e.msg(3).and_then(|any| any.bytes(2)) {
                        out.insert((kind, e.text(2)), v.to_vec());
                    }
                }
            }
        }
        Ok(out)
    }

    /// In this order, without the ones Spotify doesn't know
    pub(super) async fn songs(&self, uris: &[String]) -> Result<Vec<Track>> {
        let mut seen = HashSet::new();
        let wanted: Vec<_> = uris.iter().filter(|u| seen.insert(*u)).map(|u| (TRACK, u.clone())).collect();
        let details = self.metadata(&wanted).await?;
        let read = |u: &String| Some(read_track(u, Msg(details.get(&(TRACK, u.clone()))?)));
        Ok(uris.iter().filter_map(read).filter(|t| !t.name.is_empty()).collect())
    }

    pub async fn artist(&self, id: &str) -> Result<ArtistExtra> {
        let uri = format!("spotify:artist:{id}");
        let d = self.metadata(&[(VISUAL_IDENTITY, uri.clone()), (REPUTATION, uri.clone())]).await?;
        let mut out = ArtistExtra::default();
        if let Some(b) = d.get(&(VISUAL_IDENTITY, uri.clone())) {
            out.banner = read_banner(Msg(b));
        }
        if let Some(b) = d.get(&(REPUTATION, uri)) {
            out.followers = Msg(b).int(1);
            out.monthly_listeners = Msg(b).int(4);
        }
        Ok(out)
    }
}

/// 16 bytes to the id used in links
pub(super) fn base62(gid: &[u8]) -> String {
    const DIGITS: &[u8; 62] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let Ok(b) = <[u8; 16]>::try_from(gid) else { return String::new() };
    let mut n = u128::from_be_bytes(b);
    let mut out = [b'0'; 22];
    for d in out.iter_mut().rev() {
        *d = DIGITS[(n % 62) as usize];
        n /= 62;
    }
    out.iter().map(|c| *c as char).collect()
}

fn artist_refs(m: Msg, n: u32) -> Vec<ArtistRef> {
    m.msgs(n).map(|a| ArtistRef { id: base62(a.bytes(1).unwrap_or(&[])), name: a.text(2) }).collect()
}

pub(super) fn read_album(m: Msg) -> Album {
    let id = base62(m.bytes(1).unwrap_or(&[]));
    let kind = ["album", "album", "single", "compilation", "single"].get(m.int(4) as usize).copied().unwrap_or("album");
    let d = m.msg(6).unwrap_or_default();
    let date: Vec<String> = [(1, 4), (2, 2), (3, 2)]
        .into_iter()
        .map(|(n, w)| (d.sint(n), w))
        .take_while(|(v, _)| *v > 0)
        .map(|(v, w)| format!("{v:0w$}"))
        .collect();
    Album {
        uri: if id.is_empty() { String::new() } else { format!("spotify:album:{id}") },
        id,
        name: m.text(2),
        album_type: kind.into(),
        release_date: date.join("-"),
        images: images(m, 9, 17),
        artists: artist_refs(m, 3),
        ..Default::default()
    }
}

pub(super) fn read_track(uri: &str, m: Msg) -> Track {
    Track {
        id: uri_id(uri),
        uri: uri.to_owned(),
        name: m.text(2),
        duration_ms: m.sint(7).max(0) as u64,
        artists: artist_refs(m, 4),
        album: m.msg(3).map(read_album),
        explicit: m.int(9) == 1,
        kind: "track".into(),
        ..Default::default()
    }
}

fn read_banner(m: Msg) -> Option<String> {
    let all: Vec<(u64, String)> =
        m.msg(6)?.msgs(1).filter_map(|i| Some((i.int(2), picture_url(&i.msg(1)?.text(1))?))).collect();
    // 0 default, 1 small, 2 large, 3 extra large
    all.into_iter().max_by_key(|(size, _)| if *size == 0 { 1 } else { *size * 2 }).map(|(_, u)| u)
}
