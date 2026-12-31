//! The artist page's overview: popular songs, their latest release, liked songs, and a shelf for
//! each kind of release.

use super::{ArtistTab, discography::GROUPS};
use crate::{
    model::ArtistRef,
    ui::{
        cards::{CardRow, release_line},
        prelude::*,
    },
};

impl App {
    pub(super) fn artist_overview(&mut self, ui: &mut Ui, a: &ArtistPage, key: &str) {
        let w = ui.available_width();
        let latest = a.own_releases().max_by(|x, y| x.release_date.cmp(&y.release_date));
        match latest {
            Some(al) if w >= 640.0 => {
                let gap = 36.0;
                let side = (w * 0.28).clamp(190.0, 260.0).floor();
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    part(ui, w - side - gap, |ui| self.popular_songs(ui, a, key));
                    ui.add_space(gap);
                    part(ui, side, |ui| self.latest_card(ui, al, side));
                });
            }
            Some(al) => {
                self.popular_songs(ui, a, key);
                ui.add_space(28.0);
                self.latest_row(ui, al);
            }
            None => self.popular_songs(ui, a, key),
        }
        ui.add_space(32.0);

        let liked = self.liked_by(&a.artist.id);
        if !liked.is_empty() {
            section_head(ui, "In your Liked Songs", None);
            self.track_cards(ui, &format!("artist-liked:{}", a.artist.id), &liked);
            ui.add_space(28.0);
        }
        self.release_shelves(ui, a);
    }

    fn popular_songs(&mut self, ui: &mut Ui, a: &ArtistPage, key: &str) {
        let more = self.artists.view.more;
        let label = (a.top.len() > 5).then_some(if more { "Show less" } else { "Show more" });
        if section_head(ui, "Popular", label) {
            self.artists.view.more = !more;
        }
        if a.top.is_empty() {
            return empty(ui, "No songs found", "");
        }
        let by = [ArtistRef::from(&a.artist)];
        let first = if more { 10 } else { 5 };
        self.track_list(ui, key, &a.top, ListOpts { art: true, first, by: &by, ..Default::default() });
    }

    /// The newest release as one large card, `w` wide.
    fn latest_card(&mut self, ui: &mut Ui, al: &Album, w: f32) {
        section_head(ui, "Latest release", None);
        let (rect, _) = ui.allocate_exact_size(vec2(w, w + 56.0), Sense::hover());
        self.release_card(ui, rect, al);
    }

    /// The same as a row, for narrow windows.
    fn latest_row(&mut self, ui: &mut Ui, al: &Album) {
        section_head(ui, "Latest release", None);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width().min(520.0), 104.0), Sense::hover());
        let id = Id::unique(("latest-row", &al.id));
        let resp = ui.interact(r, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        describe(&resp, &al.name);
        let over = pointed_at(ui, r);
        ui.painter().rect_filled(r, R_CARD, lerp_color(tone().hover, tone().raised, hover_t(ui, id, over)));
        let cover = Rect::from_min_size(r.min + vec2(10.0, 10.0), vec2(84.0, 84.0));
        art(ui, cover, model::pick_image(&al.images, 120).as_deref(), R_ART, ic::ALBUM);
        let x = cover.right() + 16.0;
        let (y1, y2) = two_lines(r.center().y, 16.0, 13.0);
        let g = line_galley(ui, &al.name, semi(16.0), TEXT, r.right() - x - 64.0);
        ui.painter().galley(pos2(x, y1), g, TEXT);
        ui.painter().text(pos2(x, y2), Align2::LEFT_TOP, release_line(al), body(13.0), tone().dim);

        let key = format!("album:{}", al.id);
        let here = self.is_ctx(&key);
        let playing = here && self.pb.playing;
        let c = pos2(r.right() - 34.0, r.center().y);
        if (over || playing) && play_dot(ui, c, 40.0, playing, id.with("play")).clicked() {
            self.play_or_pause(here, Act::PlayKey(key));
        } else if resp.clicked() {
            self.open(Route::Album(al.id.clone()));
        }
    }

    /// The artist's songs among Liked Songs, if those have been loaded.
    fn liked_by(&self, artist: &str) -> Vec<Track> {
        let theirs = |t: &&Track| t.artists.iter().any(|a| a.id == artist);
        self.colls.get("liked").map(|c| c.tracks.iter().filter(theirs).cloned().collect()).unwrap_or_default()
    }

    fn release_shelves(&mut self, ui: &mut Ui, a: &ArtistPage) {
        let fit = CardRow::of(ui.available_width()).fit;
        for (group, title) in GROUPS {
            let items: Vec<&Album> = a.albums.iter().filter(|al| al.album_group == group).collect();
            if items.is_empty() {
                continue;
            }
            if section_head(ui, title, (items.len() > fit).then_some("Show all")) {
                self.artists.view.go_to(ArtistTab::Discography, Some(group));
            }
            self.shelf(ui, items.len(), |s, ui, rect, i| s.release_card(ui, rect, items[i]));
            ui.add_space(28.0);
        }
    }
}

/// One of the parts that lie next to each other, `w` wide.
fn part(ui: &mut Ui, w: f32, add: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(vec2(w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.set_width(w);
        add(ui);
    });
}
