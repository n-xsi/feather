//! Spotify's own search, for playlists. The Web API's leaves out the ones Spotify made.

use super::{lists::owner, pictures::picture_url, services::Desktop};
use crate::{
    clock,
    model::{Image, Owner, Playlist},
    spotify::{api::urlencode, proto::Msg},
};
use anyhow::Result;
use std::{collections::hash_map::RandomState, hash::BuildHasher as _};

pub(super) const SEARCH: &str = "/searchview/v3/search";

impl Desktop {
    pub async fn find_playlists(&self, text: &str) -> Result<Vec<Playlist>> {
        let path = format!(
            "{SEARCH}?query={}&entity_types=playlist&limit=20&timestamp={}&request_id={}",
            urlencode(text),
            clock::now_ms(),
            random_uuid(),
        );
        let answer = self.call_any(&path, None).await?.unwrap_or_default();
        Ok(Msg(&answer).msgs(1).filter_map(read_hit).collect())
    }
}

fn read_hit(m: Msg) -> Option<Playlist> {
    let uri = m.text(1);
    let about = m.msg(7).unwrap_or_default();
    let by_spotify = about.int(2) != 0;
    Some(Playlist {
        id: uri.strip_prefix("spotify:playlist:")?.to_owned(),
        uri,
        name: m.text(2),
        images: picture_url(&m.text(3)).map(|url| Image { url, width: 0 }).into_iter().collect(),
        owner: if by_spotify {
            owner("spotify".into())
        } else {
            Owner { display_name: about.text(5), ..Default::default() }
        },
        ..Default::default()
    })
}

/// The search wants one with each request.
pub(super) fn random_uuid() -> String {
    let [a, b] = [(); 2].map(|_| RandomState::new().hash_one(0));
    let variant = (b >> 48) & 0x3fff | 0x8000;
    format!("{:08x}-{:04x}-4{:03x}-{variant:04x}-{:012x}", a >> 32, (a >> 16) & 0xffff, a & 0xfff, b & 0xffff_ffff_ffff)
}
