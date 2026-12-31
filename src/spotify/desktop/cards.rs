//! Cards for the home page's shelves.

use super::{
    Card,
    lists::List,
    metadata::{ALBUM, ARTIST, TRACK, read_album, read_track},
    pictures::{images, pick_picture},
    services::Desktop,
};
use crate::{
    model::{capitalize, names, pick_image},
    spotify::{
        api::{context_key, uri_id},
        proto::Msg,
    },
};
use anyhow::Result;
use std::collections::{HashMap, HashSet};

/// Pictures on cards are at least this wide.
const PICTURE_PX: u32 = 300;

impl Desktop {
    /// Cards for these URIs, keyed by URI. What can't be shown is left out.
    pub(super) async fn cards(&self, uris: &[String]) -> Result<HashMap<String, Card>> {
        let mut out = HashMap::new();
        let mut seen = HashSet::new();
        let (mut playlists, mut others) = (Vec::new(), Vec::new());
        for uri in uris.iter().filter(|u| seen.insert(u.as_str())) {
            match uri.split(':').nth(1) {
                _ if context_key(uri) == "liked" => {
                    out.insert(uri.clone(), liked());
                }
                Some("playlist") => playlists.push(uri.clone()),
                Some("album") => others.push((ALBUM, uri.clone())),
                Some("artist") => others.push((ARTIST, uri.clone())),
                Some("track") => others.push((TRACK, uri.clone())),
                _ => {}
            }
        }
        let (lists, details) = tokio::join!(self.lists(&playlists, Some(0)), self.metadata(&others));
        let lists = playlists.into_iter().zip(lists?).filter_map(|(uri, l)| Some((playlist(&uri, l?), uri)));
        let details = details?.into_iter().filter_map(|((kind, uri), b)| Some((detail(kind, &uri, Msg(&b))?, uri)));
        out.extend(lists.chain(details).filter(|(card, _)| !card.title.is_empty()).map(|(card, uri)| (uri, card)));
        Ok(out)
    }
}

fn liked() -> Card {
    let (title, subtitle) = ("Liked Songs".into(), "Your library".into());
    Card { key: "liked".into(), title, subtitle, ..Default::default() }
}

fn playlist(uri: &str, l: List) -> Card {
    Card {
        key: format!("playlist:{}", uri_id(uri)),
        title: l.name,
        subtitle: if l.owner == "spotify" { "Playlist by Spotify".into() } else { "Playlist".into() },
        image: pick_picture(&l.pictures, &["default", "large", "xlarge", "small"]),
        track: None,
    }
}

/// A card from what `Desktop::metadata` says about an artist, album or song.
fn detail(kind: u32, uri: &str, m: Msg) -> Option<Card> {
    let id = uri_id(uri);
    Some(match kind {
        ARTIST => Card {
            key: format!("artist:{id}"),
            title: m.text(2),
            subtitle: "Artist".into(),
            image: pick_image(&images(m, 11, 17), PICTURE_PX),
            track: None,
        },
        ALBUM => {
            let al = read_album(m);
            let by = names(&al.artists);
            let kind = if m.int(4) == 4 { "EP".to_owned() } else { capitalize(&al.album_type) };
            Card {
                key: format!("album:{id}"),
                title: al.name,
                subtitle: if by.is_empty() { kind } else { format!("{kind} by {by}") },
                image: pick_image(&al.images, PICTURE_PX),
                track: None,
            }
        }
        TRACK => {
            let t = read_track(uri, m);
            Card {
                key: format!("track:{id}"),
                title: t.name.clone(),
                subtitle: format!("Song by {}", t.artist_line()),
                image: t.image(PICTURE_PX),
                track: Some(t),
            }
        }
        _ => return None,
    })
}
