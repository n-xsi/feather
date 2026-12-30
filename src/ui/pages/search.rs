//! Search results page.

use crate::ui::*;

impl App {
    pub(crate) fn page_search(&mut self, ui: &mut Ui) {
        let q = self.search_q.trim().to_owned();
        // Wait for a pause in typing before asking.
        if let Some(t) = self.search_edit {
            if t.elapsed() > Duration::from_millis(350) {
                self.search_edit = None;
                if !q.is_empty() && q != self.search_sent {
                    self.search_sent = q.clone();
                    self.be.send(Cmd::Search(q.clone()));
                }
            } else {
                ui.ctx().request_repaint_after(Duration::from_millis(120));
            }
        }
        if q.is_empty() {
            let how = match self.keybinds.get(Action::Search) {
                Some(k) => format!("Songs, artists, albums and playlists. {} brings you here from any page.", k.text()),
                None => "Songs, artists, albums and playlists.".to_owned(),
            };
            page_title(ui, "Search Spotify");
            ui.label(egui::RichText::new(how).font(body(14.0)).color(tone().dim));
            return;
        }
        let Some(res) = self.search.take() else {
            section_head(ui, "Songs", None);
            return bone_rows(ui, 6);
        };
        if res.tracks.is_empty() && res.artists.is_empty() && res.albums.is_empty() && res.playlists.is_empty() {
            let what = format!("Nothing found for \"{}\"", res.query);
            empty(ui, &what, "Check the spelling, or try fewer words.");
        }
        if !res.tracks.is_empty() {
            let n = res.tracks.len().min(6);
            section_head(ui, "Songs", None);
            self.track_list(ui, "search", &res.tracks[..n], ListOpts { album: true, art: true, ..Default::default() });
            ui.add_space(34.0);
        }
        if !res.artists.is_empty() {
            self.rail_head(ui, "Artists", &res.query);
            self.artist_cards(ui, &res.artists);
            ui.add_space(34.0);
        }
        if !res.albums.is_empty() {
            self.rail_head(ui, "Albums", &res.query);
            self.album_cards(ui, &res.albums);
            ui.add_space(34.0);
        }
        if !res.playlists.is_empty() {
            self.rail_head(ui, "Playlists", &res.query);
            self.playlist_cards(ui, &res.playlists);
        }
        self.search = Some(res);
    }
}
