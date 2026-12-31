//! A made-up library, and music files on this PC.

use super::sample::{ARTISTS, Sample, artist};
use crate::{
    local,
    model::{ArtistRef, Owner},
    ui::{prelude::*, sidebar::SidePrefs},
};

const PLAYLISTS: [&str; 12] = [
    "Late Night Drive",
    "Focus Flow",
    "Gym Rotation",
    "Sunday Morning",
    "Throwbacks",
    "Rainy Days",
    "Road Trip",
    "Deep Cuts",
    "Summer 2026",
    "Lo-fi Study",
    "Party Starters",
    "Acoustic",
];

const FILES: [&str; 6] = ["Night Swim", "Static Bloom", "Glasshouse", "Orbit", "Half Light", "Paper Planes"];

impl App {
    pub(super) fn preview_library(&mut self, s: &Sample) {
        self.library.loaded = true;
        self.library.playlists = PLAYLISTS.iter().enumerate().map(|(i, name)| playlist(s, i + 1, name)).collect();
        self.library.more = more(s);
        let (mut pins, mut recent) = (vec!["playlist:p3".into()], vec!["album:alGlass Houses".into()]);
        if s.real.is_some() {
            // With real songs: one made-up playlist, and real albums for the rest.
            self.library.playlists.truncate(1);
            let keys: Vec<String> = self.library.more.albums.iter().map(|a| format!("album:{}", a.id)).collect();
            pins = keys.iter().take(1).cloned().collect();
            recent = keys.into_iter().skip(1).take(3).collect();
        }
        recent.insert(0, "playlist:p1".into());
        self.side = SidePrefs { pins, recent, ..Default::default() };
    }

    pub(super) fn preview_local(&mut self, s: &Sample) {
        let file = |(i, name): (usize, &&str)| Track {
            uri: format!("{}C:/Users/you/Music/Demo/{name}.flac", local::PREFIX),
            name: (*name).into(),
            duration_ms: 180_000 + i as u64 * 13_000,
            artists: vec![ArtistRef { id: String::new(), name: ["Demo Tapes", "Kite Season"][i % 2].into() }],
            album: Some(Album {
                name: ["Bedroom Sessions", "Rough Mixes"][i % 2].into(),
                images: s.pic(100 + i),
                ..Default::default()
            }),
            kind: "track".into(),
            ..Default::default()
        };
        self.set_local(FILES.iter().enumerate().map(file).collect());
        self.local.asked = true;
        self.side.local_dirs = Some(vec!["C:\\Users\\you\\Music".into(), "D:\\Recordings".into()]);
    }
}

fn playlist(s: &Sample, i: usize, name: &str) -> Playlist {
    // One of them is someone else's, so it can't be changed.
    let (id, display_name) = if i == 4 { ("nova", "Nova") } else { ("you", "you") };
    Playlist {
        tracks: Some(serde_json::json!({ "total": 18 + (i * 37) % 140 })),
        id: format!("p{i}"),
        name: name.into(),
        images: s.pic(60 + i),
        owner: Owner { id: id.into(), display_name: display_name.into() },
        ..Default::default()
    }
}

/// Saved albums and followed artists.
fn more(s: &Sample) -> LibraryMore {
    if let Some(h) = &s.real {
        return LibraryMore {
            albums: h.albums.iter().take(12).cloned().collect(),
            artists: h.top_artists.iter().take(4).cloned().collect(),
        };
    }
    let album = |(i, name): (usize, &str)| Album { artists: vec![artist(ARTISTS[i])], ..s.album(name, 80 + i) };
    let followed = |(i, name): (usize, &&str)| Artist {
        id: format!("fa{i}"),
        name: (*name).into(),
        images: s.pic(90 + i),
        ..Default::default()
    };
    LibraryMore {
        albums: ["Midnight Static", "Glass Houses", "Paper Moons", "Low Light"]
            .into_iter()
            .enumerate()
            .map(album)
            .collect(),
        artists: ARTISTS[..3].iter().enumerate().map(followed).collect(),
    }
}
