//! Rows of cards for songs, artists, albums and playlists.

use super::Face;
use crate::ui::{prelude::*, rows::album_route};

impl App {
    /// Songs as covers. Clicking one opens its album; its button plays it, and what follows it here.
    pub fn track_cards(&mut self, ui: &mut Ui, key: &str, tracks: &[Track]) {
        self.shelf(ui, tracks.len(), |s, ui, rect, i| {
            let t = &tracks[i];
            let here = s.on_now(t).is_some();
            let (image, by) = (t.image(300), t.artist_line());
            let face = Face { image: image.as_deref(), round: false, title: &t.name, subtitle: &by };
            let (card, play) = s.card_face(ui, rect, Id::unique(("tcard", key, i)), face, here);
            if play {
                s.play_or_pause(here, Act::play(key, tracks, i));
            } else if card.double_clicked() {
                s.acts.push(Act::play(key, tracks, i));
            } else if card.clicked() {
                s.acts.extend(album_route(t).map(Act::Go));
            }
        });
    }

    pub fn artist_cards(&mut self, ui: &mut Ui, artists: &[Artist]) {
        self.shelf(ui, artists.len(), |s, ui, rect, i| {
            let a = &artists[i];
            let image = model::pick_image(&a.images, 300);
            let face = Face { image: image.as_deref(), round: true, title: &a.name, subtitle: "" };
            s.page_card(ui, rect, Id::unique(("acard", &a.id)), Route::Artist(a.id.clone()), face);
        });
    }

    pub fn album_cards(&mut self, ui: &mut Ui, albums: &[Album]) {
        self.shelf(ui, albums.len(), |s, ui, rect, i| {
            let al = &albums[i];
            let by = model::names(&al.artists);
            let image = model::pick_image(&al.images, 300);
            let face = Face { image: image.as_deref(), round: false, title: &al.name, subtitle: &by };
            s.page_card(ui, rect, Id::unique(("alcard", &al.id)), Route::Album(al.id.clone()), face);
        });
    }

    /// An album or single on its artist's page, where it says when it came out instead of who it's by.
    pub fn release_card(&mut self, ui: &mut Ui, rect: Rect, al: &Album) {
        let about = release_line(al);
        let image = model::pick_image(&al.images, 300);
        let face = Face { image: image.as_deref(), round: false, title: &al.name, subtitle: &about };
        self.page_card(ui, rect, Id::unique(("release", &al.id)), Route::Album(al.id.clone()), face);
    }

    pub fn playlist_cards(&mut self, ui: &mut Ui, playlists: &[Playlist]) {
        self.shelf(ui, playlists.len(), |s, ui, rect, i| {
            let p = &playlists[i];
            let about = model::clean_html(&p.description);
            let about = if about.is_empty() { s.playlist_line(p) } else { about };
            let image = model::pick_image(&p.images, 300);
            let face = Face { image: image.as_deref(), round: false, title: &p.name, subtitle: &about };
            s.page_card(ui, rect, Id::unique(("plcard", &p.id)), Route::Playlist(p.id.clone()), face);
        });
    }

    /// Cards from Spotify's home page: click to open, or play from the button.
    pub fn spotify_cards(&mut self, ui: &mut Ui, title: &str, cards: &[Card]) {
        self.shelf(ui, cards.len(), |s, ui, rect, i| {
            let c = &cards[i];
            let here = match &c.track {
                Some(t) => s.on_now(t).is_some(),
                None => s.is_ctx(&c.key),
            };
            let round = c.key.starts_with("artist:");
            let face = Face { image: c.image.as_deref(), round, title: &c.title, subtitle: &c.subtitle };
            let (card, play) = s.card_face(ui, rect, Id::unique(("spcard", title, i)), face, here);
            if play {
                s.play_or_pause(here, play_card(title, cards, i));
            } else if card.double_clicked() && c.track.is_some() {
                s.acts.push(play_card(title, cards, i));
            } else if card.clicked() {
                let to = match &c.track {
                    Some(t) => album_route(t),
                    None => Route::from_key(&c.key),
                };
                s.acts.extend(to.map(Act::Go));
            }
        });
    }
}

/// What a release is and when it came out, or whose it is where the artist only appears on it.
pub fn release_line(al: &Album) -> String {
    let kind = match (al.album_group.as_str(), al.album_type.as_str()) {
        ("appears_on", _) => al.artists.first().map(|a| a.name.clone()).unwrap_or_default(),
        (_, "single") if al.total_tracks > 3 => "EP".into(),
        (_, kind) => model::capitalize(kind),
    };
    [kind.as_str(), al.year()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ")
}

/// Plays card `i` of a row. A song isn't a page of its own: like others on Home, it plays from its
/// row, followed by radio.
fn play_card(title: &str, cards: &[Card], i: usize) -> Act {
    if cards[i].track.is_none() {
        return Act::PlayKey(cards[i].key.clone());
    }
    let tracks = cards.iter().filter_map(|c| c.track.clone()).collect();
    let index = cards[..i].iter().filter(|c| c.track.is_some()).count();
    Act::Play { key: format!("home:{title}"), tracks, index }
}
