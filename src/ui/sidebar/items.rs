//! What the library is made of, in the order the user chose.

use super::{LibKind, LibSort};
use crate::ui::{filter::Filter, prelude::*};

/// Something in the library.
#[derive(Default)]
pub struct LibItem {
    pub key: String,
    pub title: String,
    pub kind: LibKind,
    /// What's said under it: the album's artists, or whose playlist it is unless it's the user's own.
    pub by: String,
    /// Artist or owner, to sort and filter by.
    pub creator: String,
    /// How many songs a playlist has, if that's known.
    pub songs: u32,
    pub image: Option<String>,
}

impl LibItem {
    pub fn art(&self, ui: &Ui, rect: Rect, r: u8) {
        let (round, glyph) = match self.kind {
            LibKind::Playlist => (r, ic::LIST),
            LibKind::Album => (r, ic::ALBUM),
            LibKind::Artist => ((rect.width() / 2.0) as u8, ic::PERSON),
        };
        art(ui, rect, self.image.as_deref(), round, glyph);
    }
}

impl App {
    /// Everything in the library, as Spotify orders it: Liked Songs, playlists, saved albums and
    /// followed artists. Covers are at least `px` wide.
    pub fn lib_items(&self, px: u32) -> Vec<LibItem> {
        let liked = LibItem { key: "liked".into(), title: "Liked Songs".into(), ..Default::default() };
        let playlists = self.library.playlists.iter().map(|p| {
            let owner = &p.owner.display_name;
            LibItem {
                key: format!("playlist:{}", p.id),
                title: p.name.clone(),
                kind: LibKind::Playlist,
                by: if self.is_mine(p) { String::new() } else { format!("By {owner}") },
                creator: owner.clone(),
                songs: p.total(),
                image: model::pick_image(&p.images, px),
            }
        });
        let albums = self.library.more.albums.iter().map(|al| {
            let by = model::names(&al.artists);
            LibItem {
                key: format!("album:{}", al.id),
                title: al.name.clone(),
                kind: LibKind::Album,
                creator: by.clone(),
                by,
                songs: 0,
                image: model::pick_image(&al.images, px),
            }
        });
        let artists = self.library.more.artists.iter().map(|a| LibItem {
            key: format!("artist:{}", a.id),
            title: a.name.clone(),
            kind: LibKind::Artist,
            creator: a.name.clone(),
            image: model::pick_image(&a.images, px),
            ..Default::default()
        });
        std::iter::once(liked).chain(playlists).chain(albums).chain(artists).collect()
    }

    /// Whether the user made this playlist themselves.
    fn is_mine(&self, p: &Playlist) -> bool {
        p.owner.display_name.is_empty() || self.me.as_ref().is_some_and(|m| m.id == p.owner.id)
    }

    /// What's said under a playlist: whose it is, or how long if it's the user's own.
    pub fn playlist_line(&self, p: &Playlist) -> String {
        match (self.is_mine(p), p.total()) {
            (false, _) => format!("By {}", p.owner.display_name),
            (true, 0) => String::new(),
            (true, n) => plural(n as usize, "song"),
        }
    }

    /// Library entries of `kind` (all if none) with `filter` in their title or creator, in the chosen
    /// order: Liked Songs first, then pins.
    pub fn sorted_items(&self, kind: Option<LibKind>, filter: &str, px: u32) -> Vec<LibItem> {
        let filter = Filter::of(filter);
        let mut items = self.lib_items(px);
        items.retain(|it| kind.is_none_or(|k| k == it.kind) && filter.takes([it.title.as_str(), &it.creator]));
        match self.side.sort {
            LibSort::Recent => self.sort_by_played(&mut items),
            LibSort::Alpha => items.sort_by_key(|it| it.title.to_lowercase()),
            LibSort::Creator => items.sort_by_key(|it| (it.creator.to_lowercase(), it.title.to_lowercase())),
        }
        items.sort_by_key(|it| match &it.key {
            k if k == "liked" => 0,
            k if self.side.pins.contains(k) => 1,
            _ => 2,
        });
        items
    }

    /// What was played here last, then what Spotify says was, then the rest as it was.
    fn sort_by_played(&self, items: &mut [LibItem]) {
        let jump: &[Shortcut] = self.home.as_ref().map_or(&[], |h| &h.jump);
        items.sort_by_key(|it| {
            let here = self.side.recent.iter().position(|k| *k == it.key).map(|i| (0, i));
            let there = || jump.iter().position(|s| s.key == it.key).map(|i| (1, i));
            here.or_else(there).unwrap_or((2, 0))
        });
    }
}
