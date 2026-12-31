//! Songs, artists and albums that don't exist, and pictures to stand in for their covers.

use super::var;
use crate::{
    model::{ArtistRef, Image},
    ui::prelude::*,
};

pub struct Sample {
    /// `FEATHER_PREVIEW_SONGS` swaps the made-up songs for real ones.
    pub real: Option<Home>,
    /// Addresses of covers.
    pics: Vec<String>,
    pub made_up: Vec<Track>,
    /// The songs shown on the pages: the real ones, if there are any.
    pub tracks: Vec<Track>,
}

impl Sample {
    pub fn new() -> Self {
        let file = var("SONGS").and_then(|p| std::fs::read(p).ok());
        let real: Option<Home> = file.and_then(|b| serde_json::from_slice(&b).ok());
        let pics = real.as_ref().map_or_else(pictures, covers);
        let mut s = Sample { real, pics, made_up: Vec::new(), tracks: Vec::new() };
        s.made_up = (1..=24).map(|i| s.track(i)).collect();
        s.tracks = match &s.real {
            Some(h) => h.recent.iter().chain(&h.top_tracks).chain(&h.all_time).cloned().collect(),
            None => s.made_up.clone(),
        };
        s
    }

    /// The images of something with number `i`.
    pub fn pic(&self, i: usize) -> Vec<Image> {
        self.cover(i).into_iter().map(|url| Image { url, width: 640 }).collect()
    }

    pub fn cover(&self, i: usize) -> Option<String> {
        (!self.pics.is_empty()).then(|| self.pics[i % self.pics.len()].clone())
    }

    pub fn album(&self, name: &str, i: usize) -> Album {
        Album {
            id: format!("al{name}"),
            name: name.into(),
            release_date: "2024-01-01".into(),
            artists: vec![artist(ARTISTS[i % ARTISTS.len()])],
            images: self.pic(i),
            ..Default::default()
        }
    }

    fn track(&self, i: usize) -> Track {
        let version = if i.is_multiple_of(7) { " (Extended Version)" } else { "" };
        let mut artists = vec![artist(ARTISTS[i % ARTISTS.len()])];
        if i.is_multiple_of(5) {
            artists.push(artist(ARTISTS[(i + 3) % ARTISTS.len()]));
        }
        Track {
            id: format!("t{i}"),
            uri: format!("spotify:track:{i:022}"),
            name: format!("{}{version}", TITLES[(i - 1) % TITLES.len()]),
            duration_ms: 150_000 + i as u64 * 7_000,
            artists,
            album: Some(self.album(ALBUMS[i % ALBUMS.len()], i)),
            explicit: i.is_multiple_of(4),
            kind: "track".into(),
            ..Default::default()
        }
    }
}

pub fn artist(name: &str) -> ArtistRef {
    ArtistRef { id: format!("a{name}"), name: name.into() }
}

/// A picture on this PC, as an address.
pub fn picture(path: &str) -> String {
    format!("file://{}", path.replace('\\', "/"))
}

/// The pictures in the folder `FEATHER_PREVIEW_ART`.
fn pictures() -> Vec<String> {
    let files = var("ART").and_then(|dir| std::fs::read_dir(dir).ok());
    files.into_iter().flatten().flatten().map(|f| picture(&f.path().display().to_string())).collect()
}

/// The covers of real songs.
fn covers(h: &Home) -> Vec<String> {
    let of_songs = h.recent.iter().chain(&h.top_tracks).filter_map(|t| t.album.as_ref());
    let mut out: Vec<String> = Vec::new();
    for img in h.albums.iter().chain(of_songs).filter_map(|a| a.images.first()) {
        if !out.contains(&img.url) {
            out.push(img.url.clone());
        }
    }
    out
}

pub const TITLES: [&str; 24] = [
    "Neon Harbor",
    "Slow Satellites",
    "Paper Lanterns",
    "Afterglow Avenue",
    "Velvet Static",
    "Northbound",
    "Copper Skies",
    "Silent Engines",
    "Golden Hour Loop",
    "Weightless",
    "City of Glass",
    "Low Orbit",
    "Polaroid Summer",
    "Echo Chamber",
    "Midnight Arcade",
    "Saltwater",
    "Hollow Bones",
    "First Light",
    "Distant Signals",
    "Lavender Haze Machine",
    "Overpass",
    "Quiet Riot of the Heart",
    "Cassette Dreams",
    "Undertow",
];

pub const ARTISTS: [&str; 8] = [
    "Nova Lane",
    "The Hollows",
    "Iris Vale",
    "Kite Season",
    "Marlow Bay",
    "Static Gardens",
    "June Arrow",
    "Pale Comets",
];

pub const ALBUMS: [&str; 7] =
    ["Midnight Static", "Glass Houses", "Paper Moons", "Low Light", "Satellite Hearts", "Coastlines", "Night Bloom"];
