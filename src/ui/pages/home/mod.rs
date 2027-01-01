mod featured;

use crate::{
    clock,
    ui::{prelude::*, settings::CONNECT_INFO},
};
use featured::{GUTTER, featured_size};

pub const SECTION: f32 = 38.0;

/// From Spotify, with what was played in private mode. Ours don't have that.
const RECENT: [&str; 2] = ["Recently played", "Jump back in"];

impl App {
    pub fn page_home(&mut self, ui: &mut Ui) {
        let Some(home) = self.home.take() else {
            return bones(ui);
        };
        let shelves = std::mem::take(&mut self.shelves);
        let is = |s: &Shelf, title: &str| s.title.eq_ignore_ascii_case(title);
        let private = self.settings.private.lately(clock::now_secs());
        let theirs: Vec<&Shelf> =
            shelves.iter().filter(|s| !(private && RECENT.iter().any(|title| is(s, title)))).collect();
        let has = |title: &str| theirs.iter().any(|s| is(s, title));

        // top songs, or recent ones for new accounts
        let (title, key, songs) = if home.top_tracks.is_empty() {
            ("Recently played", "recent", &home.recent)
        } else {
            ("On repeat", "top", &home.top_tracks)
        };
        if !songs.is_empty() {
            self.featured(ui, title, key, songs);
            ui.add_space(SECTION);
        }
        // the column has these if there's room
        if !self.page.column_jumps {
            self.jump_shelf(ui, &home.jump, SECTION);
        }
        if key != "recent" && !home.recent.is_empty() && !has("Recently played") {
            self.home_section(ui, "Recently played", |s, ui| s.track_cards(ui, "recent", &home.recent));
        }

        // Spotify's shelves first, then ours for what those don't have
        for shelf in &theirs {
            self.home_section(ui, &shelf.title, |s, ui| s.spotify_cards(ui, &shelf.title, &shelf.cards));
        }
        if shelves.is_empty() {
            self.connect_offer(ui);
        }
        if !home.top_artists.is_empty() && !has("Your top artists") {
            self.home_section(ui, "Your top artists", |s, ui| s.artist_cards(ui, &home.top_artists));
        }
        if !home.albums.is_empty() {
            self.home_section(ui, "Saved albums", |s, ui| s.album_cards(ui, &home.albums));
        }
        if !home.all_time.is_empty() {
            self.home_section(ui, "All-time favorites", |s, ui| s.track_cards(ui, "alltime", &home.all_time));
        }
        if self.library.playlists.len() > 1 && !has("Your playlists") {
            let playlists: Vec<Playlist> = self.library.playlists.iter().take(16).cloned().collect();
            self.home_section(ui, "Your playlists", |s, ui| s.playlist_cards(ui, &playlists));
        }
        self.shelves = shelves;
        self.home = Some(home);
    }

    pub(super) fn home_section(&mut self, ui: &mut Ui, title: &str, add: impl FnOnce(&mut Self, &mut Ui)) {
        self.rail_head(ui, title, "");
        add(self, ui);
        ui.add_space(SECTION);
    }

    /// Until it's connected or turned down
    fn connect_offer(&mut self, ui: &mut Ui) {
        let offered = match self.desktop {
            DesktopState::Off => self.settings.offer_connect,
            DesktopState::Waiting => true,
            DesktopState::On => false,
        };
        if !offered {
            return;
        }
        Frame::new().fill(tone().hover).corner_radius(R_CARD).inner_margin(Margin::symmetric(24, 22)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new("Daily Mix, Discover Weekly and more").font(heavy(18.0)));
            ui.add_space(4.0);
            ui.scope(|ui| {
                ui.set_max_width(ui.available_width().min(680.0));
                ui.add(egui::Label::new(egui::RichText::new(CONNECT_INFO).font(body(14.0)).color(tone().dim)).wrap());
            });
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                self.connect_button(ui);
                if self.desktop == DesktopState::Waiting {
                    quiet(ui, "Waiting for your browser.");
                } else if btn(ui, "Not now", Look::Soft, true).clicked() {
                    self.settings.offer_connect = false;
                    self.be.send(Cmd::ApplySettings(self.settings.clone()));
                    self.toast("You can still connect it in Settings > Account");
                }
            });
        });
        ui.add_space(SECTION);
    }
}

/// Placeholder for the first load
fn bones(ui: &mut Ui) {
    let w = ui.available_width();
    let o = ui.cursor().min;
    bone(ui, Rect::from_min_size(o + vec2(0.0, 4.0), vec2(130.0, 20.0)), 7);
    let (rows, d, beside) = featured_size(w);
    let mut y = 42.0;
    let mut x = 0.0;
    if beside {
        bone(ui, Rect::from_min_size(o + vec2(0.0, y), vec2(d, d)), R_CARD);
        x = d + GUTTER;
    }
    let list = Rect::from_min_size(o + vec2(x, y), vec2(w - x, d));
    inside(ui, list, |ui| bone_rows(ui, rows));
    y += d + SECTION;
    bone(ui, Rect::from_min_size(o + vec2(0.0, y + 4.0), vec2(170.0, 20.0)), 7);
    ui.allocate_space(vec2(w, y + 42.0));
    bone_cards(ui, 1);
}
