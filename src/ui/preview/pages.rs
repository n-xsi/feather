//! The page a preview opens, and what's on it.

use super::{
    sample::{ALBUMS, Sample, picture},
    var,
};
use crate::{
    clock,
    config::load_json,
    history::Played,
    model::ArtistRef,
    spotify::ArtistExtra,
    ui::{
        onboarding::{Login, Setup, Welcome},
        pages::{ArtistTab, ArtistView},
        prelude::*,
        stage::Beside,
    },
};

impl App {
    pub(super) fn preview_page(&mut self, s: &Sample) {
        let page = std::env::var("FEATHER_PREVIEW").unwrap_or_default();
        self.nav.route = match page.as_str() {
            "login" => {
                self.phase = Phase::Login(Login::default());
                return;
            }
            "setup" => {
                self.phase = Phase::Setup(Setup::default());
                return;
            }
            "full" | "full-queue" => {
                if page == "full-queue" {
                    self.stage.beside = Beside::Queue;
                }
                self.preview_lyrics(s, false);
                self.stage.open = true; // no real full screen in a preview
                return;
            }
            "lyrics" | "lyrics-ar" => {
                self.preview_lyrics(s, page == "lyrics-ar");
                Route::Lyrics
            }
            "search" => self.preview_search(s),
            "artist" | "album" => {
                let album = page == "album";
                self.cached_artist(album).unwrap_or_else(|| self.made_up_artist(s, album))
            }
            "queue-page" => {
                self.pb.queue = s.tracks.iter().skip(14).take(4).cloned().collect();
                self.pb.rest_total = 37;
                Route::Queue
            }
            "history" => self.preview_history(s),
            "playlist" => Route::Playlist("p1".into()),
            "library" => Route::Library(None),
            "local" => Route::Local,
            "settings" => Route::Settings,
            "welcome" | "welcome-back" => {
                self.welcome = Welcome { open: true, back: page == "welcome-back" };
                Route::Home
            }
            _ => Route::Home,
        };
    }

    /// The one playlist that can be opened.
    pub(super) fn preview_playlist(&mut self, s: &Sample) {
        let mut c = Collection {
            key: "playlist:p1".into(),
            kind: Some(Kind::Playlist),
            id: "p1".into(),
            title: "Late Night Drive".into(),
            image: s.cover(7),
            description: "Songs for the drive home, after the city goes quiet.".into(),
            owner: "Preview".into(),
            total: s.tracks.len() as u32,
            tracks: s.tracks.clone(),
            complete: true,
            ..Default::default()
        };
        if s.real.is_some() {
            // Its cover: that of an album which isn't shown in the library itself.
            let saved = |a: &&Album| self.library.more.albums.iter().any(|b| b.id == a.id);
            let album = s.tracks.iter().filter_map(|t| t.album.as_ref()).find(|a| !saved(a));
            let images = album.map(|a| a.images.clone()).unwrap_or_default();
            c.image = images.first().map(|i| i.url.clone());
            if let Some(p) = self.library.playlists.first_mut() {
                p.images = images;
            }
        }
        self.requested.insert(c.key.clone());
        self.colls.insert(c.key.clone(), c);
    }

    fn preview_search(&mut self, s: &Sample) -> Route {
        let query = "midnight".to_owned();
        self.search.text = query.clone();
        self.search.sent = query.clone();
        self.search.results = self.home.as_ref().map(|h| SearchResults {
            query,
            tracks: s.tracks.iter().take(12).cloned().collect(),
            artists: h.top_artists.clone(),
            albums: h.albums.clone(),
            playlists: self.library.playlists.clone(),
        });
        Route::Search
    }

    /// Plays spread over the last few days, a few minutes apart.
    fn preview_history(&mut self, s: &Sample) -> Route {
        let mut at = clock::now_secs() - 600;
        let play = |(i, t): (usize, &Track)| {
            at -= t.duration_ms / 1000 + if i % 9 == 8 { 20 * 3600 } else { 40 };
            Played { track: t.clone(), at, context: (i % 3 == 0).then(|| "playlist:p1".to_owned()) }
        };
        self.history.plays = s.tracks.iter().cycle().take(40).enumerate().map(play).collect();
        self.history.asked = true;
        Route::History
    }

    /// A real artist from the cache, by the id in `FEATHER_PREVIEW_ARTIST`, or their album in
    /// `FEATHER_PREVIEW_ALBUM`.
    fn cached_artist(&mut self, album: bool) -> Option<Route> {
        let id = var("ARTIST")?;
        let key = format!("artist:{id}");
        let mut a: ArtistPage = load_json(&key)?;
        model::dedupe_by_name(&mut a.top);
        self.artists.pages.insert(key, a);
        if let Some(songs) = load_json(&format!("artist-songs:{id}")) {
            self.artists.songs.insert(id.clone(), songs);
        }
        self.artists.view = ArtistView::on_tab(&id, artist_tab());
        if album {
            let id = var("ALBUM").unwrap_or_default();
            let key = format!("album:{id}");
            if let Some(c) = load_json(&key) {
                self.colls.insert(key.clone(), c);
                self.requested.insert(key);
                return Some(Route::Album(id));
            }
        }
        Some(Route::Artist(id))
    }

    fn made_up_artist(&mut self, s: &Sample, album: bool) -> Route {
        let page = artist_page(s);
        let newest = page.albums[0].clone();
        self.artists.pages.insert("artist:ar1".into(), page);
        self.artists.songs.insert("ar1".into(), s.tracks.clone());
        self.artists.view = ArtistView::on_tab("ar1", artist_tab());
        if !album {
            return Route::Artist("ar1".into());
        }
        let c = album_page(s, newest);
        let route = Route::Album(c.id.clone());
        self.requested.insert(c.key.clone());
        self.colls.insert(c.key.clone(), c);
        route
    }
}

fn artist_tab() -> ArtistTab {
    match var("TAB").as_deref() {
        Some("songs") => ArtistTab::Songs,
        Some("discography") => ArtistTab::Discography,
        _ => ArtistTab::Overview,
    }
}

fn artist_page(s: &Sample) -> ArtistPage {
    let release = |i: usize| {
        let name = format!("{} {}", ALBUMS[i % ALBUMS.len()], ["", "II", "III"][i / 7]);
        let (group, kind) = match i {
            0..=3 => ("album", "album"),
            4..=10 => ("single", "single"),
            _ => ("appears_on", "album"),
        };
        Album {
            album_group: group.into(),
            album_type: kind.into(),
            total_tracks: if kind == "single" { 1 + (i as u32 % 5) } else { 12 },
            release_date: format!("{}-0{}-01", 2026 - i / 2, 1 + i % 9),
            ..s.album(name.trim(), 50 + i)
        }
    };
    ArtistPage {
        artist: Artist {
            id: "ar1".into(),
            name: "Nova Lane".into(),
            genres: vec!["indie pop".into(), "bedroom pop".into()],
            images: s.pic(12),
            ..Default::default()
        },
        top: s.tracks.iter().take(5).cloned().collect(),
        albums: (0..14).map(release).collect(),
        // A banner and numbers, as with the extra sign-in.
        extra: var("BANNER").map_or_else(ArtistExtra::default, |file| ArtistExtra {
            banner: Some(picture(&file)),
            followers: 1_204_311,
            monthly_listeners: 4_812_907,
        }),
    }
}

/// The page of an album by the made-up artist, with songs of its own.
fn album_page(s: &Sample, al: Album) -> Collection {
    let artists = vec![ArtistRef { id: "ar1".into(), name: "Nova Lane".into() }];
    let al = Album { label: "Harbor Lights Records".into(), artists: artists.clone(), ..al };
    let song = |t: &Track| Track { album: Some(al.clone()), artists: artists.clone(), ..t.clone() };
    let tracks: Vec<Track> = s.tracks.iter().take(11).map(song).collect();
    Collection {
        key: format!("album:{}", al.id),
        kind: Some(Kind::Album),
        id: al.id.clone(),
        title: al.name.clone(),
        year: al.year().to_owned(),
        image: al.images.first().map(|i| i.url.clone()),
        total: tracks.len() as u32,
        artists,
        tracks,
        complete: true,
        ..Default::default()
    }
}
