//! A made-up home page, and shelves like Spotify's.

use super::{
    sample::{ALBUMS, ARTISTS, Sample},
    var,
};
use crate::ui::prelude::*;

impl App {
    pub(super) fn preview_home(&mut self, s: &Sample) {
        self.home = Some(match &s.real {
            Some(h) => Home { jump: h.albums.iter().skip(8).take(5).map(shortcut).collect(), ..h.clone() },
            None => made_up(s),
        });
        // As if Spotify's own home page was connected.
        if var("SHELVES").is_some() {
            self.desktop = DesktopState::On;
            self.shelves = shelves(s);
        }
    }
}

fn shortcut(a: &Album) -> Shortcut {
    Shortcut {
        key: format!("album:{}", a.id),
        title: a.name.clone(),
        subtitle: a.artists.first().map(|x| x.name.clone()).unwrap_or_default(),
        image: a.images.first().map(|i| i.url.clone()),
    }
}

fn made_up(s: &Sample) -> Home {
    let songs = |skip: usize, n: usize| s.tracks.iter().skip(skip).take(n).cloned().collect();
    let artist = |i: usize| Artist {
        id: format!("ar{i}"),
        name: ARTISTS[i % ARTISTS.len()].into(),
        images: s.pic(30 + i),
        ..Default::default()
    };
    let jump = |i: usize| Shortcut {
        key: format!("album:j{i}"),
        title: ALBUMS[i % ALBUMS.len()].into(),
        subtitle: ARTISTS[(i + 2) % ARTISTS.len()].into(),
        image: s.cover(70 + i),
    };
    Home {
        recent: songs(0, 8),
        top_tracks: songs(8, 8),
        top_artists: (1..=8).map(artist).collect(),
        albums: (1..=8).map(|i| s.album(ALBUMS[i % ALBUMS.len()], 40 + i)).collect(),
        all_time: songs(12, 10),
        jump: (1..=5).map(jump).collect(),
        slow_at: 0,
    }
}

fn shelves(s: &Sample) -> Vec<Shelf> {
    const BY: &str = "Playlist by Spotify";
    let card = |kind: &str, title: &str, subtitle: &str, i: usize| Card {
        key: format!("{kind}:s{i}"),
        title: title.into(),
        subtitle: subtitle.into(),
        image: s.cover(i),
        track: None,
    };
    let playlist = |title: &str, i: usize| card("playlist", title, BY, i);
    let mut jump: Vec<Card> = (0..9)
        .map(|i| match i % 3 {
            0 => card("album", ALBUMS[i % ALBUMS.len()], "Album by Nova Lane", 40 + i),
            1 => card("artist", ARTISTS[i % ARTISTS.len()], "Artist", 40 + i),
            _ => playlist("Evening Acoustic", 40 + i),
        })
        .collect();
    jump.insert(1, Card { key: "liked".into(), ..card("", "Liked Songs", "Your library", 0) });
    let song = |t: &Track| Card {
        key: format!("track:{}", t.id),
        title: t.name.clone(),
        subtitle: format!("Song by {}", t.artist_line()),
        image: t.image(300),
        track: Some(t.clone()),
    };
    let yours = ["Discover Weekly", "Release Radar", "On Repeat", "Repeat Rewind", "Time Capsule"];
    let shelf = |title: &str, cards: Vec<Card>| Shelf { title: title.into(), cards };
    vec![
        shelf("Made For Preview", (1..=6).map(|i| playlist(&format!("Daily Mix {i}"), i)).collect()),
        shelf("Jump back in", jump),
        shelf(
            "Recommended Stations",
            (0..12).map(|i| playlist(&format!("{} Radio", ARTISTS[i % ARTISTS.len()]), 20 + i)).collect(),
        ),
        shelf("Uniquely yours", yours.iter().enumerate().map(|(i, name)| playlist(name, 60 + i)).collect()),
        shelf("New for you", s.tracks.iter().take(9).map(song).collect()),
    ]
}
