//! Playlist, album and Liked Songs pages: what it is on the left, which stays while its songs
//! scroll past on the right.

mod info;
mod side;

use crate::{
    model::ArtistRef,
    ui::{
        pages::{ArtistTab, ArtistView},
        prelude::*,
    },
};
use info::{Info, long_date};

/// The least width with room for the songs beside the cover.
const BESIDE: f32 = 720.0;

impl App {
    pub fn page_collection(&mut self, ui: &mut Ui, key: &str) {
        let Some(c) = self.colls.remove(key) else {
            return bones(ui);
        };
        let album = c.kind == Some(Kind::Album);
        // An album's own details travel with its tracks.
        let al = c.tracks.iter().find_map(|t| t.album.clone()).filter(|_| album).unwrap_or_default();
        let info = Info::of(&c, &al, self.me.as_ref().map_or("", |m| &m.display_name));

        let w = ui.available_width();
        let origin = ui.cursor().min;
        if w >= BESIDE {
            let side_w = (w * 0.29).clamp(228.0, 320.0).floor();
            let list = Rect::from_min_max(pos2(origin.x + side_w + 40.0, origin.y), pos2(origin.x + w, f32::INFINITY));
            let songs = ui.scope_builder(egui::UiBuilder::new().max_rect(list), |ui| {
                self.collection_songs(ui, key, &c, &al);
            });
            let end = songs.response.rect.bottom();
            let side = Rect::from_min_max(origin, pos2(origin.x + side_w, end));
            let h = self.collection_side(ui, side, key, &c, &info);
            ui.advance_cursor_after_rect(Rect::from_min_size(origin, vec2(w, h.max(end - origin.y))));
        } else {
            self.collection_top(ui, key, &c, &info);
            ui.add_space(24.0);
            self.collection_songs(ui, key, &c, &al);
        }
        if let Some(a) = c.artists.first().filter(|a| album && !a.id.is_empty()) {
            self.more_by(ui, a, &c);
        }
        self.colls.insert(key.to_owned(), c);
    }

    fn collection_songs(&mut self, ui: &mut Ui, key: &str, c: &Collection, al: &Album) {
        if c.tracks.is_empty() && c.complete {
            return match c.kind {
                Some(Kind::Liked) => empty(ui, "No liked songs yet", "Click a song's heart, and it shows up here."),
                Some(Kind::Album) => empty(ui, "No songs here", "Spotify lists none for this album."),
                _ => empty(ui, "No songs yet", "Right-click any song and choose Add to playlist."),
            };
        }
        let album = c.kind == Some(Kind::Album);
        let by = if album { &c.artists[..] } else { &[] };
        let edit = c.kind == Some(Kind::Playlist) && c.complete && self.can_edit(&c.id);
        self.track_list(ui, key, &c.tracks, ListOpts { album: !album, art: !album, edit, first: 0, by });
        if !c.complete {
            bone_rows(ui, 3);
        }
        release_details(ui, al);
    }

    /// The other releases of an album's artist, once their page is loaded.
    fn more_by(&mut self, ui: &mut Ui, a: &ArtistRef, c: &Collection) {
        let to = Route::Artist(a.id.clone());
        let Some(page) = self.artists.pages.get(&format!("artist:{}", a.id)) else {
            return self.request(&to);
        };
        let others = page.own_releases().filter(|al| al.id != c.id && al.name != c.title);
        let mut others: Vec<Album> = others.cloned().collect();
        if others.is_empty() {
            return;
        }
        others.sort_by(|x, y| y.release_date.cmp(&x.release_date));
        ui.add_space(44.0);
        if section_head(ui, &format!("More by {}", a.name), Some("Discography")) {
            self.artists.view = ArtistView::on_tab(&a.id, ArtistTab::Discography);
            self.open(to);
        }
        self.shelf(ui, others.len(), |s, ui, rect, i| s.release_card(ui, rect, &others[i]));
    }
}

/// When an album came out and on which label, small, like the back of a sleeve.
fn release_details(ui: &mut Ui, al: &Album) {
    let date = long_date(&al.release_date);
    let released = if date.is_empty() { String::new() } else { format!("Released {date}") };
    let lines: Vec<&str> = [released.as_str(), &al.label].into_iter().filter(|s| !s.is_empty()).collect();
    if lines.is_empty() {
        return;
    }
    ui.add_space(18.0);
    for line in lines {
        let g = line_galley(ui, line, body(12.5), tone().faint, ui.available_width() - 16.0);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), g.size().y), Sense::hover());
        ui.painter().galley(r.min + vec2(16.0, 0.0), g, TEXT);
    }
}

/// The page's shapes while it loads.
fn bones(ui: &mut Ui) {
    let w = ui.available_width();
    let o = ui.cursor().min;
    if w < BESIDE {
        let d = (w * 0.3).clamp(96.0, 168.0);
        bone(ui, Rect::from_min_size(o, vec2(d, d)), R_CARD);
        bone(ui, Rect::from_min_size(o + vec2(d + 22.0, 14.0), vec2(w * 0.4, 24.0)), 8);
        ui.add_space(d + 24.0);
        return bone_rows(ui, 6);
    }
    let d = (w * 0.29).clamp(228.0, 320.0);
    bone(ui, Rect::from_min_size(o, vec2(d, d)), R_CARD);
    bone(ui, Rect::from_min_size(o + vec2(0.0, d + 22.0), vec2(d * 0.7, 24.0)), 8);
    bone(ui, Rect::from_min_size(o + vec2(0.0, d + 60.0), vec2(d * 0.45, 12.0)), 6);
    let list = Rect::from_min_max(o + vec2(d + 40.0, 0.0), pos2(o.x + w, f32::INFINITY));
    inside(ui, list, |ui| bone_rows(ui, 9));
}
